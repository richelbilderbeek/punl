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
| R1.1 | All requirements are kept in [`docs/requirements.md`](https://github.com/richelbilderbeek/punl/blob/main/docs/requirements.md), in a table for each section | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L588) |
| R1.1.1 | A table of requirements has the columns 'ID' (such as `R1.1`), 'Requirement' (its text), 'Status' and 'Proof' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L591) |
| R1.1.2 | The status of a requirement is 'Done' or 'To do' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L593) |
| R1.1.3 | The 'Proof' column links to one or more pieces of proof that the requirement is done: a test in the code, a screenshot or a GitHub issue that has been closed with success | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L594) |
| R1.1.4 | The pieces of proof are numbered, e.g. '1, 2, 3' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L597) |
| R1.1.5 | The proof for a requirement with the 'To do' status always links to a GitHub issue | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L598) |
| R1.2 | Each requirement has a number, `Ra.b`, where `a` is its section and `b` its place in the section (and `Ra.b.c` for a part of a requirement) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L83) |
| R1.2.1 | Each requirement that is done is tested by one minimal test, of which the documentation says which requirement it tests, such as `/// Tests R1.2: ...` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L85) |
| R1.3 | The section headings are numbered successively, starting at 1, such as '1. Requirements'. The requirements of a section start with the number of their section, such as `R1.`, and are numbered successively, as are their parts | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L117) |
| R1.4 | When a requirement mentions another section, such as [the 'Start level' screen](#start-level-screen), [the 2D view](#7-the-2d-view) or [the main menu](#main-menu), it links to that section | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2565) |

## 2. General

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R2.1 | The game is called 'Punl: a 2D Journey' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L152) |
| R2.2 | It is a game inspired by the book 'The Planiverse' by A.K. Dewdney | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2293) |
| R2.3 | The website properly attributes the book as its source of inspiration | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L660) |
| R2.4 | The game is a true 2D platform game, which means that there is no hidden third dimension that keeps, for example, floating blocks in place, nor is there a background possible | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1038) |
| R2.5 | The game is a 1-player game, in which the player controls the Ardean called Yendred | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L651) |
| R2.6 | The game makes clear what the story is, on the screen at the start of a level: the player travels over the land of Arde, eastwards, from Punizla to Vanizla, on the continent of Ajem Kollosh. The levels scroll from left to right: from west to east | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L657) |
| R2.7 | The game can be played online, on the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L669) |
| R2.7.1 | In the online game, every level can be played: the levels of the journey, [the tutorial level](#16-tutorial-level) and the levels of the menu screens. As a web browser has no files, these levels are part of the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1803) |
| R2.7.2 | In the online game, the music and the sounds are heard. As web browsers only allow sound after the player has pressed a key, clicked or touched the page, the sound starts then | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1841) |
| R2.7.3 | A script converts the game to WebAssembly, which Bevy supports | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L670) |
| R2.7.4 | The home page of the website has the link 'Play online', right after the description of the game, that opens the game on a page of its own, in a new tab. There is no 'Play online' page | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L671) |
| R2.8 | The game can be played on a regular desktop and a tablet | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1856) |
| R2.9 | The cross is spelled 'cross', without a capital, as it is not a name | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1726) |
| R2.10 | A block that holds an item is a crate: it is never called a power-up block | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1747) |
| R2.11 | In English text, the names of species are written with a capital at each word, e.g. 'Jirri Basla', 'Balat Srar', 'Bes Sallur', 'Bar Prala', 'Mil Dwili' and 'Tahti Neml' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2130) |
| R2.11.1 | Filenames of species stay in lowercase | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2132) |
| R2.11.2 | The nsana are written in lowercase, as humans write 'human' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2133) |
| R2.12 | Tba Kryd is an Ardean nsana | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3147) |
| R2.13 | Yendred is an Ardean nsana | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3148) |
| R2.14 | In the book, Yendred and Tba Kryd take a balloon together and encounter a gigantic Bes Sallur. This is described at pages 191-195 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3155) |
| R2.15 | Whenever there is a disagreement between the book 'The Planiverse' by A. K. Dewdney and the game, it is the book that is true | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3166) |
| R2.16 | The game is allowed to take some liberty from the book to make the game more fun to play | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3168) |
| R2.17 | At [the 'Arde' page](arde.md), all nsana on Arde are named and described | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3208) |
| R2.18 | At [the 'Arde' page](arde.md), under 'Geography', is a section 'Weather': a table with the columns 'When' (the time of the day), 'Rain' (yes/no) and 'Wind' (how the wind blows) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3177) |
| R2.19 | At [the 'Arde' page](arde.md), the table of the nsana in the book has a column 'Sprite', before 'Name', with a sprite of each nsana. Each sprite is clickable and links to the file of that sprite. The sprites are made by the script [`scripts/create_nsana_sprites.py`](https://github.com/richelbilderbeek/punl/blob/main/scripts/create_nsana_sprites.py) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3232) |
| R2.20 | The game is true 2D: sprites do not overlap, as they cannot in a 2D world. The only exceptions are when overlap improves the gameplay, e.g. when a player is hit by a spike | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2063) |
| R2.21 | At [the 'Arde' page](arde.md), the 'Weather' table has a column 'Sun', after 'Wind', that shows at which angle the sun is above the horizon, for each time of the day | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3189) |
| R2.22 | Punl is a fangame that will always be free of charge | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2866) |
| R2.23 | Punl is still in development | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2892) |
| R2.24 | The website and the README link to the page of Punl on [itch.io](https://richelbilderbeek.itch.io/punl) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2906) |
| R2.25 | Every new version of Punl is uploaded to [itch.io](https://richelbilderbeek.itch.io/punl), as the version that runs in web browsers, from [#159](https://github.com/richelbilderbeek/punl/issues/159) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2956) |
| R2.26 | The website has a 'Devlog' page with a post for each version since version 0.39, the first version on itch.io, each linking to the same post on [the devlog on itch.io](https://richelbilderbeek.itch.io/punl/devlog), from [#162](https://github.com/richelbilderbeek/punl/issues/162) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2967) |
| R2.27 | The page of Punl on [itch.io](https://richelbilderbeek.itch.io/punl) has the colors of the website: a black background, white text, and links in the link color of the website (#ff5030), from [#164](https://github.com/richelbilderbeek/punl/issues/164) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3005), [2](images/itch_io_page.png) |
| R2.28 | Every version since version 0.39, the first version on itch.io, has a post on [the devlog on itch.io](https://richelbilderbeek.itch.io/punl/devlog), from [#164](https://github.com/richelbilderbeek/punl/issues/164) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3018) |
| R2.29 | The website has an 'About the game' page, after 'Home' in the menu, that holds the text that Punl is a fangame, which will always be free of charge, and that it is still in development. The home page does not hold that text, from [#165](https://github.com/richelbilderbeek/punl/issues/165) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2876) |
| R2.30 | Upon a new release, the devlog post is posted to LinkedIn | To do | [1](https://github.com/richelbilderbeek/punl/issues/177) |

## 3. Technical

Requirements about the code of the game.

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R3.1 | The code is at <https://github.com/richelbilderbeek/punl> | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L567) |
| R3.2 | Written in Rust, using the Bevy game engine | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L576) |
| R3.3 | Developed using test-driven development: write a minimal test first, commit, confirm that the code is broken, fix the code, confirm that the code works again, then commit and push | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L582) |
| R3.4 | The game finds its levels wherever it is started from, as it finds its images | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L637) |
| R3.5 | The game builds cleanly: building the game and its tests gives no warnings. The CI script that checks the build fails on a warning | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1006) |
| R3.6 | The game runs without warnings | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L745) |
| R3.7 | The code follows the style of the Clippy linter, in the pedantic setting. A CI script checks this | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1012) |
| R3.8 | The game uses continuous integration scripts to assure quality. The requirements for the continuous integration scripts can be found in the section 'Continuous integration' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1934) |
| R3.9 | The Rust crate of the game is `punl` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L158) |
| R3.10 | All graphics are placeholders, that will be replaced by human-created graphics in the future | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L546) |
| R3.11 | All sound effects and music are placeholders, that will be replaced by human-created sound effects and music in the future | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L556) |
| R3.12 | The game supplies a script at [`docs/scripts/build_and_run.sh`](https://github.com/richelbilderbeek/punl/blob/main/docs/scripts/build_and_run.sh) that builds and runs the game, from [#173](https://github.com/richelbilderbeek/punl/issues/173) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3106) |

## 4. Game

General requirements for the game.

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R4.1 | The game has two modes: 'Beginner' and 'Expert'. The game starts in Beginner mode | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L311) |
| R4.2 | The game keeps track of the game mode. The first time the game is started, the tutorial is started. When the player leaves or finishes the tutorial, the game is in Beginner mode. When the player finishes Beginner mode, the game is in Expert mode. When the player finishes Expert mode, the game stays in Expert mode | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L821), [2](https://github.com/richelbilderbeek/punl/issues/136) |
| R4.3 | The game tracks how much time is spent in a run. Only time in the levels is counted, i.e. from the moment a first key is pressed to the moment the last key is pressed to touch the finish line | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3944) |
| R4.4 | The game supports multiple languages: English, which is the default, and Swedish | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/locale.rs#L175) |
| R4.4.1 | The texts of the game are kept in [Fluent](https://projectfluent.org/) files, `assets/locales/<language>/<name>.ftl`: one folder per language, with the same files | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/locale.rs#L194) |
| R4.4.1.1 | Each line of a Fluent file holds a key and its text, and the code only uses the keys | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/locale.rs#L196) |
| R4.4.1.2 | Every key of the texts exists in every language | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/locale.rs#L198) |
| R4.4.2 | All texts of the game are in these files, in every language | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/locale.rs#L248), [2](screenshots/2026-12-24_release_0_24/menu_swedish.png) |

## 5. Controls

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R5.1 | By default, the arrow keys move, the up key (the up arrow) makes the player jump and the action key (Space) makes the player do an action | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/controls.rs#L526) |
| R5.1.1 | Holding the action key for three seconds triggers a flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4258) |
| R5.2 | Escape goes back to [the main menu](#main-menu) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4216) |
| R5.3 | Keys are shown as images of keys, not as words: an arrow key as a key with an arrow on it. This is so in the game (such as on [the 'Options' screen](#options-screen) and in the hints of [the main menu](#main-menu)) and on the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/key_text.rs#L282), [2](screenshots/2026-12-24_release_0_24/options.png) |
| R5.4 | In the menu screens and in the game, the control keys are always shown, only as the images of those keys, so that the game can be played well on a tablet | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3183), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R5.4.1 | At the bottom left, the left and right keys are shown next to each other, with the Escape key above these, with some empty vertical space | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3185), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R5.4.2 | At the bottom right, the up and down keys are shown next to each other, with the action key above these, with some empty vertical space | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3187), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R5.4.3 | The left, right, up and down keys are at least twice as big as the other keys | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3189), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R5.4.4 | The keys do not overlap with [the Ardean View](#6-ardean-view) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3190), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R5.5 | The controls provide for the game being played on either a regular desktop and a tablet: the symbols of the control keys can be pressed/clicked at all times and do exactly the same as pressing these keys on a keyboard | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3298), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R5.6 | Whenever a key is active (e.g. the action key is pressed or clicked), this is made visible by highlighting that key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4298) |
| R5.7 | There is no key for running, i.e. the player character cannot run | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3111) |
| R5.8 | On a PC, the game can be controlled by keyboard, mouse and gamepad | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2940) |
| R5.9 | On a tablet, holding a finger on the game in the web browser does not select, zoom, scroll or open a menu of the browser | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2745) |
| R5.10 | If a user presses Right on both the keyboard and the D-pad, the player moves to the right. When 1 of these is released, the player must keep moving to right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3025) |

## 6. Ardean View

[![The Ardean View](screenshots/2026-12-21_screens/ardean_view.png){ width="384" }](screenshots/2026-12-21_screens/ardean_view.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R6.1 | The twist of the game is the Ardean View, which shows the 1D view that a 2D character has of the world | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L1008), [2](images/home_ardean_view.png) |
| R6.2 | The Ardean View is inspired by the book 'The Planiverse' by A.K. Dewdney | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1094) |
| R6.3 | The Ardean View is the only view, unless (1) the player uses a flashbang, or (2) [the 2D view](#7-the-2d-view) is shown in [developer mode](#20-developer-mode) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2236), [2](images/how_to_play_flashbang.png) |
| R6.4 | The Ardean View is a circle around the character, as big as fits on the screen, drawn over [the 2D view](#7-the-2d-view) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L956), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R6.5 | The circle is 20 pixels thick. In the Ardean View, it is visible whether the player has thick skin: the view of a player with thick skin is twice as thick | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L968), [2](screenshots/2026-12-21_screens/ardean_view.png) |
| R6.6 | At each angle, the circle shows the color of the outline of the first block that the character sees in that direction. The character cannot look behind anything | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L903), [2](images/how_to_play_ardean_view.png) |
| R6.7 | The Ardean View shows the lighter color when it sees a horizontal outline, and the darker color when it sees a vertical outline | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L1065), [2](images/how_to_play_ardean_view.png) |
| R6.8 | The Ardean View sees the outlines of enemies as they are drawn, at any angle. A slanted line has a color between the lighter and the darker color: the steeper the line, the darker | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L1137), [2](images/how_to_play_ardean_view.png) |
| R6.9 | The Ardean View sees enemies and power-ups too, with the same rules as tiles. Enemies and power-ups are only shown as images in [the 2D view](#7-the-2d-view) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L1084), [2](images/how_to_play_ardean_view.png) |
| R6.10 | The Ardean View updates when the character moves | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L1026) |
| R6.11 | Whatever the zoom, the character sees 13 blocks far in all directions in the Ardean View, so that, in the menu screens, it also sees the enemies in the corners of the room | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L1232) |
| R6.12 | How far the player can see is called 1 Ardean Distance, or 1 AD for short | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L1370) |
| R6.13 | The Ardean View shows the position of the sun, when the sun is in view | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L792), [2](screenshots/2026-12-26_release_0_32/sun.png) |

## 7. The 2D View

The 2D view shows the level as it is: the view of a regular 2D platform game.

[![The 2D view](images/two_d_view.png){ width="384" }](images/two_d_view.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R7.1 | The 2D view shows the level as a regular 2D platform game would: its blocks, the player, the enemies and the items as their sprites | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4323), [2](images/two_d_view.png) |
| R7.1.1 | The 2D view is shown in [developer mode](#20-developer-mode) (with F1), after triggering a flashbang, after dying, and while a level is cleared | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4325), [2](images/two_d_view.png) |
| R7.1.2 | When the 2D view is not shown, only [the Ardean View](#6-ardean-view) is shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4327), [2](images/two_d_view.png) |
| R7.2 | The 2D view is shown at the zoom in which the screen is around 20 blocks wide | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2173), [2](images/two_d_view.png) |
| R7.2.1 | When the 2D view is hidden, the zoom is set back, so that the player is half the screen tall | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2174), [2](images/two_d_view.png) |
| R7.2.2 | The zoom of the 2D view is the same wherever the 2D view is shown: in the menu, in the game or elsewhere | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2176), [2](images/two_d_view.png) |
| R7.3 | The 2D view shows a different version of the sprites. These 2D view sprites have the same outline, but do have features on the insides | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2000), [2](screenshots/2026-12-26_release_0_31/sprites_2d.png) |
| R7.3.1 | On every screen, also in the 'Opening sequence', the insides of the main character are only shown when the 2D view is shown, such as after a flashbang or in 2D view mode. Otherwise, the main character is shown as its outline only | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L1937) |

## 8. Sprites

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R8.1 | The images are SVG files, with placeholder outlines of the characters | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L522), [2](sprites/player_1.svg) |
| R8.2 | For [the Ardean View](#6-ardean-view), every sprite and tile is only an outline, without lines inside it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L721), [2](sprites/harmless_walker.svg) |
| R8.2.1 | For [the 2D View](#7-the-2d-view), every sprite in [the Ardean View](#6-ardean-view) has a version with its internals having features as well | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1321), [2](sprites_2d/player_1.svg) |
| R8.2.2 | The insides of a 2D View sprite resemble the insides of what it shows. For example, all animals have muscles and organs, and a walker enemy has three compartments, separated by harder bone-like tissue | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1344), [2](sprites_2d/harmless_walker.svg) |
| R8.3 | Vertical lines are always darker than horizontal lines, in every sprite and tile, as vertical lines are more dangerous: these indicate cliffs. The steeper a line, the darker | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L692), [2](sprites/aggressive_floater.svg) |
| R8.4 | The player and the power-ups (the cross and the extra life) are original outlines of lines at any angle and curves, darker when steeper, as enemies are. [The Ardean View](#6-ardean-view) sees the outlines of power-ups as they are drawn | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L890), [2](sprites/cross.svg) |
| R8.5 | As the game is a true 2D game, sprites can never overlap, as there is no third spatial dimension. The exception to this rule is when this rule hurts gameplay too much | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/physics.rs#L567) |
| R8.5.1 | Sprites cannot float in the air, as the game is a true 2D game: without support, things fall down. Exceptions are things or organisms that float, such as balloons and the flying snake | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1849) |
| R8.6 | The shrine of Dahl Radam cannot be walked through, neither by the player nor the enemy. Instead, they either bounce against it and/or have to travel over it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L361) |
| R8.7 | All sprite outlines are drawn such that they are maximally distinguishable in [the Ardean View](#6-ardean-view), using the full color of the rainbow | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L330) |
| R8.8 | Pieces of enemy sprite outlines that are dangerous to the player are brightly colored, in magenta, red or orange | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L373), [2](sprites/aggressive_walker.svg) |
| R8.9 | Pieces of enemy sprite outlines that are harmless to the player are brightly colored, in green or cyan | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L387), [2](sprites/harmless_floater.svg) |
| R8.10 | Neutral mobs have sprite outlines that are less bright, with the exception of the nsana | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L407), [2](sprites/bar_prala.svg) |
| R8.11 | The sprite outlines of nsana are brightly colored blue | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L418), [2](sprites/nsana.svg) |

## 9. The player

[![player_1](sprites/player_1.svg){ width="48" }](sprites/player_1.svg) [![player_2](sprites/player_2.svg){ width="48" }](sprites/player_2.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R9.1 | A player is an nsana: 0.8 blocks wide and 2 blocks high (an Ardean in Table 3), with 2 legs and 4 arms, 2 arms at each side | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3666), [2](sprites/player_1.svg) |
| R9.2 | The game is zoomed in so that the player fills half of the screen's height | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3658), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R9.3 | The player is always in the center of the screen, and can move left and right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3515), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R9.4 | At the start of a level there is an invisible wall, so that neither the player nor enemies can fall off the level at its left side | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3479) |
| R9.5 | The outline of the player looks like the continuous track of a tank, with long parts of alternating colors | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3150), [2](sprites/player_1.svg) |
| R9.5.1 | When the player moves to the right, the track rotates clockwise; to the left, counter-clockwise, so that the player seems to drive itself | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3152), [2](sprites/player_1.svg) |
| R9.5.2 | When the player moves 10 pixels to the right, its outline moves 10 pixels clockwise | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3154), [2](sprites/player_1.svg) |
| R9.6 | The player sprite never overlaps with an enemy sprite: the player bounces off an enemy. The only exception is when an enemy stabs the player with a spike | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L547) |
| R9.7 | The player can push a walker enemy, by walking against a side of it without a spike. This way, the player can push a walker enemy into a lower area. A walker enemy that falls into quicksand sinks into it, and dies when its head is under the quicksand | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3406) |
| R9.8 | A player starts with 3 lives | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/players.rs#L127) |
| R9.9 | When the player touches an extra life, the player gets one more life, with a sound | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2857) |
| R9.10 | When the player touches a cross, the player gets thick skin, with a 1 second sound effect: its sprite keeps the same size, but its outline is twice as thick. A player can only get thick skin once | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2898) |
| R9.11 | When a player with thick skin is hit, the player loses its thick skin and is invincible for 5 seconds, with a 1 second sound effect. The player sprite flickers while invincible | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3893) |
| R9.12 | When a player finishes a level with thick skin, the player starts the next level with thick skin too | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3378) |
| R9.13 | Like all nsana, the main character too ducks for other characters to pass: when the player walks west into an nsana, the player lies down, two blocks wide and one block high, and the nsana walks east over it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L447) |
| R9.13.1 | When the main character ducks, all it can do is wait or use a flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L450) |
| R9.13.2 | When the nsana has passed, the main character stands up again | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L451) |
| R9.14 | The player can hold a balloon with 1 arm, as in the 'Opening sequence' [![player_1_balloon](sprites/player_1_balloon.svg){ width="24" }](sprites/player_1_balloon.svg) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L762) |

## 10. Blocks

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.1 | Different tiles have different colors, to distinguish them, apart from the crates of the second kind, of which the contents are a surprise | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L668) |

### Crates

A crate is left there by the inhabitants of Arde. What is inside is a surprise until it is opened.

[![question_up](sprites/tiles/question_up.svg){ width="48" }](sprites/tiles/question_up.svg) [![question_up](sprites/design_tiles/question_up.svg){ width="48" }](sprites/design_tiles/question_up.svg) [![power_up_block_up](sprites/design_tiles/power_up_block_up.svg){ width="48" }](sprites/design_tiles/power_up_block_up.svg) [![extra_life_block_up](sprites/design_tiles/extra_life_block_up.svg){ width="48" }](sprites/design_tiles/extra_life_block_up.svg) [![flashbang_block_up](sprites/design_tiles/flashbang_block_up.svg){ width="48" }](sprites/design_tiles/flashbang_block_up.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.2 | A crate is in the ground. The player opens it by standing on it and pressing Down, after which it turns into a ground block, and its item appears above it. Jumping does not open it. A crate does one of these things: | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2673) |
| R10.2.1 | turn into a ground block, without an item | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2758) |
| R10.2.2 | create a cross | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2766) |
| R10.2.3 | create an extra life | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2774) |
| R10.2.4 | create a flashbang. Its tile is `flashbang_block_up`, see 'Flashbang' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2781) |
| R10.2.5 | every level has crates in its ground, among which crates that do each of these things. Their tiles are `question_up`, `power_up_block_up`, `extra_life_block_up` and `flashbang_block_up` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1194) |
| R10.2.6 | a crate only shows a line at its top: a simple horizontal dark-yellow line, one block wide. The rest of it is in the ground, hidden from [the 2D view](#7-the-2d-view). It always has a regular ground block at its left and at its right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1113) |
| R10.2.7 | all crates look the same: what is inside a crate is a surprise to the player until opening it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1088) |
| R10.2.8 | a crate that creates a cross is not opened when the player already has thick skin. It can be opened once the player has lost its thick skin | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2805) |

### Quicksand

[![quicksand](sprites/tiles/quicksand.svg){ width="48" }](sprites/tiles/quicksand.svg) [![quicksand](sprites/design_tiles/quicksand.svg){ width="48" }](sprites/design_tiles/quicksand.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.3 | Instead of pits, a level has patches of quicksand, two blocks deep, under a firm-looking crust | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1377) |
| R10.3.1 | Due to the way quicksand comes to be, from water that is trapped in a hollow, quicksand is at the same height as the regular ground blocks around it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1405), [2](screenshots/2026-12-25_release_0_28/quicksand.png) |
| R10.3.2 | The sprite of quicksand reflects quicksand in a 2D world: only its top line is visible. The top line is not perfectly straight, but has a subtle wobble, due to the nature of quicksand | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L1151), [2](sprites/tiles/quicksand.svg) |
| R10.3.3 | Unlike lava, quicksand does not kill the player that touches it: the player sinks slowly into it and cannot jump out of it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1379) |
| R10.3.4 | The player dies when its head is under the quicksand | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1381) |

### Water

[![water](sprites/tiles/water.svg){ width="48" }](sprites/tiles/water.svg) [![water](sprites/design_tiles/water.svg){ width="48" }](sprites/design_tiles/water.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.4 | Some lower areas hold water instead of quicksand. The player can walk through water | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1439) |
| R10.4.1 | Water is flat, hence its sprite is a blue horizontal line | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1823) |

### Edges of lower areas

[![pit_edge](sprites/tiles/pit_edge.svg){ width="48" }](sprites/tiles/pit_edge.svg) [![pit_edge](sprites/design_tiles/pit_edge.svg){ width="48" }](sprites/design_tiles/pit_edge.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.5 | The ground blocks at the edges of a lower area are `pit_edge` blocks: these look the same as regular ground blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1455) |
| R10.5.1 | A walker enemy turns around at the edge of a `pit_edge` block, instead of walking into the lower area | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1457) |
| R10.5.2 | Walker enemies do walk down stairs | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1459) |

### Ground

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.6 | The ground is shown as its outline only, not its insides: a ground block shows a line only at its sides where there is no ground next to it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L549), [2](images/two_d_view.png) |
| R10.6.1 | The horizontal lines of the ground are white, its vertical lines are grey | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1238), [2](images/two_d_view.png) |
| R10.6.2 | For example, a ground block with ground at its left, right and below shows only a line at its top | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L551), [2](images/two_d_view.png) |
| R10.6.3 | The sides of the level and what is below the level count as ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L553), [2](images/two_d_view.png) |
| R10.7 | There are ground blocks and brick blocks that serve as the main blocks for the player to walk on | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1263) |
| R10.7.1 | A brick block is identical to a ground block, except that it is red | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1281), [2](screenshots/2026-12-23_release_0_22/dam.png) |
| R10.7.2 | Brick blocks are only used in levels 4 and 6, where the player enters and leaves the flat part of the mountain | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1315), [2](screenshots/2026-12-23_release_0_22/dam.png) |
| R10.7.2.1 | The brick blocks are the remnants of a dam that the citizens of each side tried to build, which has been knocked over: there are many bricks that the player walks over where the slope goes over into the flat part | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1317), [2](screenshots/2026-12-23_release_0_22/dam.png) |
| R10.8 | There are no blocks that float in the air | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1069) |

## 11. Power-ups

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R11.1 | Power-ups are never shown on-screen. There are three types of power-ups: crosses, flashbangs and extra lives | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2730) |

### The cross

[![cross](sprites/cross.svg){ width="48" }](sprites/cross.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R11.2 | Like the player, the cross is colored in alternating reds. The cross does not move | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2492), [2](sprites/cross.svg) |
| R11.3 | The cross, [`cross.svg`](https://github.com/richelbilderbeek/punl/blob/main/assets/sprites/cross.svg), is the outline of a cross: a vertical and a horizontal bar that cross in the middle, of the same size as a block | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L962), [2](sprites/cross.svg) |

### Extra life

[![extra_life](sprites/extra_life.svg){ width="48" }](sprites/extra_life.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R11.4 | The extra life, [`extra_life.svg`](https://github.com/richelbilderbeek/punl/blob/main/assets/sprites/extra_life.svg), is a heart in greens, that is stationary | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2840), [2](sprites/extra_life.svg) |

### Flashbang

[![flashbang](sprites/flashbang.svg){ width="48" }](sprites/flashbang.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R11.5 | In Beginner mode, a player starts with 3 flashbangs. In Expert mode, the player has no flashbangs and cannot pick up flashbangs | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L319) |
| R11.6 | A crate with a flashbang creates a flashbang. A player in Beginner mode that touches a flashbang gets one more flashbang. Each level has 2 crates with a flashbang, of the second kind, in its ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L352) |
| R11.6.1 | In Expert mode, crates with a flashbang are not opened | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2820) |
| R11.7 | A flashbang is triggered by holding the action key for 3 seconds, in the game and in any menu | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L402) |
| R11.7.1 | when a flashbang is triggered, a sound is played and the screen flashes white, after which [the 2D view](#7-the-2d-view) is shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L473), [2](screenshots/2026-12-23_release_0_21/flashbang.png) |
| R11.7.2 | a flashbang can also be triggered in [the 'About' screen](#about-screen), as in [the main menu](#main-menu) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L506) |
| R11.7.3 | When a flashbang is triggered, [the 2D view](#7-the-2d-view) is shown for 5 seconds, after which it fades out gradually, in 5 seconds | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L404) |
| R11.7.4 | In the game, triggering a flashbang uses it up | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L406) |
| R11.7.5 | A player without flashbangs cannot trigger a flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L407) |

## 12. Enemies

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.1 | Every enemy is an outline of lines at any angle and curves. | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L1006), [2](sprites/aggressive_walker.svg) |
| R12.2 | A sound effect is played when the player jumps on an enemy | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3692) |
| R12.3 | The outline of an enemy that walks (not one that flies, floats or swims) moves like the player's track: clockwise when it goes right, counter-clockwise when it goes left | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L778) |
| R12.4 | There are 20 enemies each with a unique combination of features | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L822) |
| R12.5 | Sprites never overlap: enemies cannot walk through blocks, enemies nor power-ups. When an enemy walks into a block, it turns around: | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bounce.rs#L168) |
| R12.5.1 | an enemy that bumps into a power-up bounces back | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bounce.rs#L188) |
| R12.5.2 | when a walker enemy bumps into a bouncing enemy, the walker enemy turns around. Their sprites do not overlap | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bounce.rs#L220) |
| R12.5.3 | walker enemies that meet do not bounce back from each other | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L641) |
| R12.5.3.1 | As is the custom of Arde, when two walkers meet, one walker lies down and the other walks over it: the stronger walker, with more spikes, lies down to let the weaker pass | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L642) |
| R12.5.3.2 | When two walkers that meet are equally strong, the walker going down (towards the edges of the continent, where it is lower) lies down, as the walker going up already has the tougher walk | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L645) |
| R12.5.3.3 | When the other has passed, the walker that lay down stands up again | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L648) |
| R12.5.4 | whenever a compartment with a spike is touched by the player, for 200 ms, a spike is drawn that extrudes from that compartment | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/spikes.rs#L296), [2](sprites/spike_up.svg) |
| R12.5.4.1 | This is one of the few exceptions where sprites may overlap: when the player and a spike overlap, it is clear that the player is hurt | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/spikes.rs#L298), [2](sprites/spike_up.svg) |
| R12.5.5 | a spike unfolds as in the physiology of [issue #1](https://github.com/richelbilderbeek/punl/issues/1): first muscles pull the red shell of the compartment open, then purple muscles push out the folded, zigzag spike until it is straight, after which the spike folds back again | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/spikes.rs#L365) |
| R12.6 | Each level introduces two or more new types of enemy, as in Table 1. Level 4, the first on Dahl Radam, introduces the bes_sallur. A level has no enemies of a type that a later level introduces. A plant_enemy is in its block in the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L907) |
| R12.7 | In each level, at least 1 in 4 enemies is of a newly introduced type | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L927) |
| R12.8 | The number of enemies goes up by 1 per level: level 1 has 6 enemies, level 2 has 7 enemies, etc. | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L939) |
| R12.8.1 | a level never has more than 2 walker enemies per 40 horizontal blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L966) |
| R12.8.2 | a level never has more than 1 floating enemy per 60 horizontal blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L982) |
| R12.8.3 | a level never has more than 1 bouncing enemy per 40 horizontal blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L994) |
| R12.9 | The requirements and the documentation of the code show which enemies are introduced at which level, in 'Table 1: which enemies are introduced at which level' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1148) |
| R12.9.1 | Table 1 has the columns 'Level', 'Enemy name' (linking to the sprite) and 'Enemy sprite' (linking to the sprite) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1150) |
| R12.9.2 | For levels that introduce more new enemies, Table 1 shows all of these | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1152) |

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
| R12.10 | There are 5 types of walker enemies. A walker enemy walks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L317) |
| R12.10.1 | all walker enemies look like half a circle, half a block high and one block wide, with the flat side at their bottom | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L336), [2](sprites/aggressive_walker.svg) |
| R12.10.2 | a walker enemy has three compartments, like 3 pie pieces over the half circle: one at its back, one in its center and one at its front | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L367), [2](sprites/aggressive_walker.svg) |
| R12.10.2.1 | Each compartment of a walker enemy has a spike, or not | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L369), [2](sprites/aggressive_walker.svg) |
| R12.10.2.2 | The outside of a compartment of a walker enemy with a spike is red, the outside of a compartment without a spike is green | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L370), [2](sprites/aggressive_walker.svg) |
| R12.10.2.3 | A walker enemy stabs with its spikes: a spike at the back or front stabs horizontally, a spike in the center stabs upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L372), [2](sprites/aggressive_walker.svg) |
| R12.10.2.4 | The player that touches a spike of a walker enemy is hurt | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L374), [2](sprites/aggressive_walker.svg) |
| R12.10.2.5 | A walker enemy that does not stab upwards can be jumped on | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L375), [2](sprites/aggressive_walker.svg) |
| R12.10.3 | all red parts of a walker enemy are of the same red, not lighter or darker | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L443), [2](sprites/aggressive_walker.svg) |
| R12.11 | The types of walker enemies, by their spikes: | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L521) |
| R12.11.1 | the harmless_walker has no spikes. It does not harm the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L537), [2](sprites/harmless_walker.svg) |
| R12.11.2 | the forward_walker only has a spike at its front, that stabs forwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L675), [2](sprites/forward_walker.svg) |
| R12.11.3 | the horizontal_walker has a spike at its front and back, and stabs in both horizontal directions | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L684), [2](sprites/horizontal_walker.svg) |
| R12.11.4 | the upwards_walker only has a spike in its center, that stabs upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L694), [2](sprites/upwards_walker.svg) |
| R12.11.5 | the aggressive_walker has all three spikes, and stabs horizontally and upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L703), [2](sprites/aggressive_walker.svg) |
| R12.11.6 | the aggressive_walker has a red underside | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L456), [2](sprites/aggressive_walker.svg) |

### plant_enemy

[![plant_enemy](sprites/plant_enemy.svg){ width="48" }](sprites/plant_enemy.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.12 | A plant enemy is always visible, also when it hides in the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2553), [2](screenshots/2026-12-23_release_0_20/cactus.png) |
| R12.13 | A plant enemy lives in a `plant_enemy` block in the ground, between two regular ground blocks. There are no pipes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/plant_enemy.rs#L144) |
| R12.13.1 | the outline of a plant_enemy never overlaps with its surroundings: the vertical lines of its block in the ground are at the sides of that block | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/plant_enemy.rs#L193) |
| R12.13.2 | a plant_enemy that comes out of the ground never overlaps with an enemy: an enemy on top of it is pushed upwards by the plant | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2609) |
| R12.13.3 | an enemy that walks into a plant_enemy turns around | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2629) |
| R12.13.4 | a plant_enemy is 1 block wide and 2 blocks high, and looks like a cactus on a short stem, that is mostly spiky | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/plant_enemy.rs#L231), [2](sprites/plant_enemy.svg) |
| R12.13.5 | A plant enemy hides in the ground for 2 seconds, rises out of it in 1 second, stays up for 1 second, then goes back | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/plant_enemy.rs#L146) |
| R12.13.6 | A plant enemy does not come out while the player is next to or on its block | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/plant_enemy.rs#L148) |
| R12.13.7 | A plant enemy cannot be jumped on | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/plant_enemy.rs#L149) |

### Balat Srar

[![balat_srar](sprites/balat_srar.svg){ width="48" }](sprites/balat_srar.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.14 | A Balat Srar is an animal in a shell that lives at the bottom of the sea, as in the book: it lies still on the bottom of the water of a lower area | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L839), [2](screenshots/2026-12-23_release_0_20/balat_srar.png) |
| R12.14.1 | a Balat Srar is completely submerged in water: it lies on the bottom of a lower area with water, which is three blocks deep | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L890), [2](screenshots/2026-12-23_release_0_20/balat_srar.png) |
| R12.14.2 | the first time the player touches a Balat Srar, the player gets energy: the player walks 50% faster for 30 seconds. A Balat Srar gives its energy once | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1374) |
| R12.14.3 | when a Balat Srar gives its energy, it also triggers a flashbang: [the 2D view](#7-the-2d-view) is shown for 30 seconds, of which it fades out in the last 5 seconds | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1398) |
| R12.14.3.1 | The flashbang of a Balat Srar does not use up a flashbang of the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1400) |
| R12.14.3.2 | In Expert mode, a Balat Srar gives no flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1401) |
| R12.14.4 | As in the book, a Balat Srar is a shellfish, lying on the bottom: 0.06 blocks wide and 0.2 blocks high (as in Table 3) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L841), [2](screenshots/2026-12-23_release_0_20/balat_srar.png) |
| R12.14.5 | A Balat Srar is a neutral mob: when the player touches it, nothing happens | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L843), [2](screenshots/2026-12-23_release_0_20/balat_srar.png) |
| R12.14.6 | As with nearly everything in a 2D world, the sprites of the player and a Balat Srar never overlap | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L844), [2](screenshots/2026-12-23_release_0_20/balat_srar.png) |

### Floating enemies

[![harmless_floater](sprites/harmless_floater.svg){ width="48" }](sprites/harmless_floater.svg) [![forward_floater](sprites/forward_floater.svg){ width="48" }](sprites/forward_floater.svg) [![downward_floater](sprites/downward_floater.svg){ width="48" }](sprites/downward_floater.svg) [![upwards_floater](sprites/upwards_floater.svg){ width="48" }](sprites/upwards_floater.svg) [![aggressive_floater](sprites/aggressive_floater.svg){ width="48" }](sprites/aggressive_floater.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.15 | There are 5 types of floating enemies. A floating enemy floats through the air, as a squid swims: it sinks slowly, then darts up towards the player. Its front is at the side of the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L797) |
| R12.15.1 | all floating enemies look like a circle, one block wide | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L170), [2](sprites/aggressive_floater.svg) |
| R12.15.2 | a floating enemy has 4 compartments, like 4 pie pieces of the circle: at its top, front, bottom and back | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L186), [2](sprites/aggressive_floater.svg) |
| R12.15.2.1 | Each compartment of a floating enemy has a spike, or not | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L188), [2](sprites/aggressive_floater.svg) |
| R12.15.2.2 | The outside of a compartment of a floating enemy with a spike is magenta, the outside of a compartment without a spike is green | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L189), [2](sprites/aggressive_floater.svg) |
| R12.15.2.3 | The player that touches a compartment of a floating enemy with a spike is hurt | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L191), [2](sprites/aggressive_floater.svg) |
| R12.15.2.4 | The player that jumps on a compartment of a floating enemy without a spike kills the floating enemy | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L193), [2](sprites/aggressive_floater.svg) |
| R12.15.3 | the harmless_floater has no spikes. It does not harm the player. It is completely green | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L239), [2](sprites/harmless_floater.svg) |
| R12.15.4 | the forward_floater only has a spike at its front, that stabs forwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L252), [2](sprites/forward_floater.svg) |
| R12.15.5 | the downward_floater only has a spike at its bottom, that stabs downwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L261), [2](sprites/downward_floater.svg) |
| R12.15.6 | the upwards_floater only has a spike at its top, that stabs upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L270), [2](sprites/upwards_floater.svg) |
| R12.15.7 | the aggressive_floater has all four spikes, and stabs in all horizontal and vertical directions | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L279), [2](sprites/aggressive_floater.svg) |
| R12.15.8 | a floating enemy always has at least 1 empty block under it: it does not sink lower than that | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1224) |

### Bouncing enemies

[![harmless_bouncer](sprites/harmless_bouncer.svg){ width="48" }](sprites/harmless_bouncer.svg) [![forward_bouncer](sprites/forward_bouncer.svg){ width="48" }](sprites/forward_bouncer.svg) [![downward_bouncer](sprites/downward_bouncer.svg){ width="48" }](sprites/downward_bouncer.svg) [![upwards_bouncer](sprites/upwards_bouncer.svg){ width="48" }](sprites/upwards_bouncer.svg) [![aggressive_bouncer](sprites/aggressive_bouncer.svg){ width="48" }](sprites/aggressive_bouncer.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.16 | There are 5 types of bouncing enemies. A bouncing enemy does not walk: it stays where it is, and jumps up 3 blocks high, again and again. Its front is at the side of the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1245) |
| R12.16.1 | all bouncing enemies look like half an ellipse, with the flat side at the bottom, one block wide and one block high | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L199), [2](sprites/aggressive_bouncer.svg) |
| R12.16.2 | a bouncing enemy has 4 compartments, as a floating enemy: at its top, front, bottom (its flat side) and back | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L228), [2](sprites/aggressive_bouncer.svg) |
| R12.16.2.1 | The outside of a compartment of a bouncing enemy with a spike is magenta, the outside of a compartment without a spike is green | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L230), [2](sprites/aggressive_bouncer.svg) |
| R12.16.2.2 | The player that touches a compartment of a bouncing enemy with a spike is hurt | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L232), [2](sprites/aggressive_bouncer.svg) |
| R12.16.2.3 | The player that jumps on a compartment of a bouncing enemy without a spike kills the bouncing enemy | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L234), [2](sprites/aggressive_bouncer.svg) |
| R12.16.3 | the harmless_bouncer has no spikes. It does not harm the player. It is completely green | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L285), [2](sprites/harmless_bouncer.svg) |
| R12.16.4 | the forward_bouncer only has a spike at its front, that stabs forwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L298), [2](sprites/forward_bouncer.svg) |
| R12.16.5 | the downward_bouncer only has a spike at its bottom, that stabs downwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L307), [2](sprites/downward_bouncer.svg) |
| R12.16.6 | the upwards_bouncer only has a spike at its top, that stabs upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L316), [2](sprites/upwards_bouncer.svg) |
| R12.16.7 | the aggressive_bouncer has all four spikes, and stabs in all horizontal and vertical directions | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L325), [2](sprites/aggressive_bouncer.svg) |

### Bes Sallur

[![bes_sallur](sprites/bes_sallur.svg){ width="192" }](sprites/bes_sallur.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.17 | A Bes Sallur is a dangerous snake, 1.8 blocks long and 0.2 blocks high (as in Table 3), that lives on Dahl Radam, as in the book | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L789), [2](screenshots/2026-12-23_release_0_23/bes_sallur.png) |
| R12.17.1 | As in the book, a Bes Sallur flies high above the ground. When a player is under it, between its head and its tail, it swoops down to trap the player: after 0.3 seconds, it dives until it lies on top of the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1144), [2](screenshots/2026-12-27_bes_sallur_flies/swoop.png) |
| R12.17.1.1 | Touching a Bes Sallur hurts the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1147) |
| R12.17.1.2 | After 3 seconds on the ground, a Bes Sallur flies up again, back to its height | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1148) |
| R12.17.2 | A Bes Sallur does not pass through ground blocks: it lands on top of the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1114) |
| R12.17.3 | Levels 4 to 6 each have 2 Bes Sallur | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L791), [2](screenshots/2026-12-23_release_0_23/bes_sallur.png) |
| R12.17.4 | A Bes Sallur flies in the top row of the level, high above the ground. While flying, it glides towards the player, as in the book it searches the ground for prey | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1186) |

### nsana

[![nsana](sprites/nsana.svg){ width="24" }](sprites/nsana.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.18 | Besides the player, there are other nsana in the game: neutral mobs, that have the same outline as the player, as the player is an nsana too, but in blues | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1775), [2](screenshots/2026-12-23_release_0_23/nsana.png) |
| R12.18.1 | When the player meets an nsana, they pass each other following the rules of nsana culture, as in Punizla in the book: the one traveling east walks over the one traveling west, who lies down | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L398) |
| R12.18.1.1 | When the player walks east into an nsana, the nsana lies down, two blocks wide and one block high, and the player walks over it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L401) |
| R12.18.1.2 | When the player has passed, the nsana that lay down stands up again | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L403) |
| R12.18.1.3 | When the player walks west into an nsana, the player ducks, see R9.13 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L404) |
| R12.18.2 | nsana walk forward until they reach an obstacle or the edge of a pit, after which they turn around | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L353) |
| R12.18.3 | Every level has 1 nsana, apart from the city levels, levels 4 and 8, which have 5 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1777), [2](screenshots/2026-12-23_release_0_23/nsana.png) |
| R12.18.4 | An nsana starts walking to the west | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1779), [2](screenshots/2026-12-23_release_0_23/nsana.png) |
| R12.18.5 | As sprites never overlap (R8.5), an nsana that meets a walker enemy walks over it, and steps down on the other side | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L314) |

### Bar Prala

[![bar_prala](sprites/bar_prala.svg){ width="48" }](sprites/bar_prala.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.19 | A Bar Prala is a mushroom: a neutral mob that is stationary. As it is only 0.08 blocks high (as in Table 3), the player steps over it. A walker enemy turns around at it, as at any obstacle. Neither overlaps it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L273), [2](screenshots/2026-12-23_release_0_23/bar_prala.png) |
| R12.19.1 | a Bar Prala is only found far away from the cities: level 5, the middle level, has 3 of these, the other levels have none | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L446) |

### Jirri Basla

[![jirri_basla](sprites/jirri_basla.svg){ width="96" }](sprites/jirri_basla.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.20 | A Jirri Basla is a crop: a neutral mob that is stationary, 2 blocks wide and 0.2 blocks high (as in Table 3). The player and enemies walk on top of it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L456), [2](screenshots/2026-12-23_release_0_23/jirri_basla.png) |
| R12.20.1 | Jirri Basla grow in the levels adjacent to the cities, levels 3 and 7, in a crop field of 9 that are all on the same height. The other levels have none | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L513), [2](screenshots/2026-12-23_release_0_23/jirri_basla.png) |
| R12.20.2 | Similar to most sprites, a player or enemy sprite never overlaps with a Jirri Basla sprite | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L314) |

### Mil Dwili

[![mil_dwili](sprites/mil_dwili.svg){ width="48" }](sprites/mil_dwili.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.21 | A Mil Dwili is an enemy that floats in the many water pits of Arde. It is 3 blocks wide and 6 blocks high (as in Table 3) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L936), [2](screenshots/2026-12-25_zoom_and_dev_mode/dev_mode.png) |
| R12.21.1 | The water pits in which a Mil Dwili floats are 6 blocks wide and 8 blocks high. Level 6 introduces the Mil Dwili | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L958), [2](screenshots/2026-12-24_release_0_24/mil_dwili.png) |
| R12.21.2 | When the player is under a Mil Dwili, the Mil Dwili extends its arms and kills the player at once, even when the player has thick skin | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1045), [2](sprites/mil_dwili_striking.svg) |
| R12.21.3 | The Mil Dwili must be visible by the player from land in [the Ardean View](#6-ardean-view). This means that it must be a bit higher than the water level | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L992), [2](screenshots/2026-12-26_release_0_31/mil_dwili_seen.png) |
| R12.21.4 | The player can bounce on the upper part of the Mil Dwili | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1021), [2](screenshots/2026-12-25_release_0_25/mil_dwili_above_water.png) |

### Tahti Neml

[![tahti_neml](sprites/tahti_neml.svg){ width="24" }](sprites/tahti_neml.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.22 | A Tahti Neml is an enemy: a small creature that burrows through the ground, as in the book. It is 0.2 by 0.08 blocks (as in Table 3). As it burrows, its sprite may overlap with ground blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tahti_neml.rs#L210), [2](sprites/tahti_neml.svg) |
| R12.22.1 | When a Tahti Neml moves through the upper layer of the ground, the ground above it shakes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tahti_neml.rs#L232) |
| R12.22.2 | When the player moves on shaking ground, the Tahti Neml digs up and tries to attack the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tahti_neml.rs#L258) |
| R12.22.3 | When a Tahti Neml touches the player, it injects poison into the player: the player is 50% slower for 30 seconds | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tahti_neml.rs#L282) |
| R12.22.4 | As the short-tailed shrew on Earth, which it is most similar to, the Tahti Neml mostly lives in the cities, in levels 4 and 8, and a few live in the other levels. Level 3 introduces the Tahti Neml | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tahti_neml.rs#L329) |

### Zar Hyet

[![zar_hyet](sprites/zar_hyet.svg){ width="24" }](sprites/zar_hyet.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.23 | A Zar Hyet is a neutral mob with the size of a roundworm: 0.01 blocks wide and 0.001 blocks high (as in Table 3), too small to be shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/zar_hyet.rs#L119) |
| R12.23.1 | Like the roundworm on Earth, a Zar Hyet walks the ground in levels with rain | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/zar_hyet.rs#L144) |
| R12.23.2 | Most Zar Hyet are found close to the fields of Jirri Basla | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/zar_hyet.rs#L183) |
| R12.23.3 | The player and enemies walk over a Zar Hyet | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/zar_hyet.rs#L201) |

### Ilma Kabosh

[![ilma_kabosh](sprites/ilma_kabosh.svg){ width="24" }](sprites/ilma_kabosh.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.24 | An Ilma Kabosh is 1.2 blocks wide and 0.3 blocks high (as in Table 3) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L719) |

### Kobor Hoot

[![kobor_hoot](sprites/kobor_hoot.svg){ width="24" }](sprites/kobor_hoot.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.25 | A Kobor Hoot is 1 x 0.3 blocks big (as in Table 3) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L638) |

### Ara Hoot

[![ara_hoot](sprites/ara_hoot.svg){ width="24" }](sprites/ara_hoot.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.26 | An Ara Hoot is 0.4 x 0.1 blocks big (as in Table 3) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L648) |

### Ra Nifid

[![ra_nifid](sprites/ra_nifid.svg){ width="24" }](sprites/ra_nifid.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.27 | As in the book, a Ra Nifid is a dangerous animal: touching it hurts the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L368) |
| R12.27.1 | Ra Nifid are present in the levels outside of the cities | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L401) |
| R12.27.2 | A Ra Nifid is 2 blocks wide and 1.6 blocks high (as in Table 3) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L410) |
| R12.27.3 | A Ra Nifid waits in its burrow: a vertical shaft of 2 blocks wide and 3 blocks deep, in which it stands with its head 1.4 blocks below the surface | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ra_nifid.rs#L222) |
| R12.27.4 | When a player comes within 4 blocks of its burrow, a Ra Nifid climbs out and dashes at the player, at twice the speed of the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ra_nifid.rs#L240) |
| R12.27.5 | While dashing, a Ra Nifid jumps over walls, as high as a player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ra_nifid.rs#L262) |
| R12.27.6 | After dashing for 3 seconds, a Ra Nifid walks back to its burrow and climbs down into it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ra_nifid.rs#L288) |

### Hadmsh Hab

[![hadmsh_hab](sprites/hadmsh_hab.svg){ width="24" }](sprites/hadmsh_hab.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.28 | A Hadmsh Hab is a neutral mob in the sea | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L658) |
| R12.28.1 | A Hadmsh Hab is a mob in the 'Opening sequence', as there the main character floats over the sea | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L691) |
| R12.28.2 | A Hadmsh Hab is 0.1 blocks wide and 0.02 blocks high (as in Table 3), too small to be shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L699) |

### Small Bes Sallur

[![small_bes_sallur](sprites/small_bes_sallur.svg){ width="48" }](sprites/small_bes_sallur.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.29 | A small Bes Sallur is an enemy: a flying creature that resembles an Earth snake. It is 1 block long. Its head is its widest part, 0.1 blocks wide, and its body gets thinner towards its tail | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/small_bes_sallur.rs#L83), [2](https://github.com/richelbilderbeek/punl/issues/101) |
| R12.29.1 | A small Bes Sallur has air trapped in its body, so that it can fly: it floats in the air and does not fall | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/small_bes_sallur.rs#L116), [2](https://github.com/richelbilderbeek/punl/issues/101) |
| R12.29.2 | For now, a small Bes Sallur is only shown in [the main menu](#main-menu), to see what it looks like | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/small_bes_sallur.rs#L137), [2](https://github.com/richelbilderbeek/punl/issues/101) |
| R12.29.3 | As in the book, the flying snake in [the main menu](#main-menu) is a small Bes Sallur: in the book, Tba Kryd is an Ardean philosopher, not an animal. Its sprite is [`small_bes_sallur.svg`](sprites/small_bes_sallur.svg) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2760) |

## 13. Screens

The rules for all screens, then the rules for each screen.

The screens and how they are connected:

```mermaid
flowchart TD
    Opening["Opening sequence"] -->|"15 seconds or Escape"| Menu["Main menu"]
    Menu -->|"Options"| Options["Options screen"]
    Options -->|"return"| Menu
    Menu -->|"About"| About["About screen"]
    About -->|"return"| Menu
    Menu -->|"Quit"| Quit(["Quit"])
    Menu -->|"Start, in the 'Tutorial' game mode"| TutorialStart["Tutorial start screen"]
    Menu -->|"Start, in the 'Beginner' or 'Expert' game mode"| LevelStart["Start level screen"]
    TutorialStart --> Playing["Game screen"]
    LevelStart -->|"2 seconds"| Playing
    Playing -->|"Escape"| Menu
    Playing -->|"player dies"| Dying["Dying"]
    Dying -->|"player has lives left"| LevelStart
    Dying -->|"player has no lives left"| GameOver["Game Over screen"]
    GameOver -->|"5 seconds"| Menu
    Playing -->|"touches finish block"| Cleared["Level cleared"]
    Cleared -->|"next level"| LevelStart
    Cleared -->|"last level"| Won["Game Won screen"]
    Cleared -->|"tutorial level"| Menu
```

### Menu screens

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.1 | There are three menu screens: [the main menu](#main-menu), the 'About' screen and the 'Options' screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L31), [2](screenshots/2026-12-24_release_0_24/options.png) |
| R13.1.1 | All menu screens show an Ardean View at the same size as in the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L33) |
| R13.1.2 | In each menu screen, the menu items fit within the circle of the Ardean View | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L80), [2](screenshots/2026-12-26_menu_items/menu.png), [3](screenshots/2026-12-26_menu_items/options.png), [4](screenshots/2026-12-26_menu_items/about.png) |
| R13.1.3 | In each menu screen, [the Ardean View](#6-ardean-view) works the same as in the game, except that in a menu screen, the character is invisible and flies | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L34) |
| R13.1.4 | In each menu screen, the player can use a flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L505) |
| R13.1.5 | In each menu screen, the player has an infinite amount of flashbangs | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L520) |
| R13.1.6 | Each menu screen has its own level, that matches its size, with multiple enemies and friendly mobs that move, so that the Ardean View changes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L58) |
| R13.1.7 | Each menu screen, as in the game, has [the 2D view](#7-the-2d-view) only shown in [developer mode](#20-developer-mode) or when the player uses a flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L175) |
| R13.1.8 | The menu screens have no enemies outside their level: the Ardean View shows the enemies of the level only | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L194) |
| R13.1.9 | The menu screens do not display the (infinite) number of flashbangs the player has | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L118) |
| R13.1.10 | All menu screens have a sun | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L763) |
| R13.1.10.1 | [The main menu](#main-menu) has the same sun position as at the start of the journey, i.e. in level 1 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L777) |
| R13.1.10.2 | [The 'About' screen](#about-screen) has the same sun position as at the halfway of the journey, i.e. in level 5 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L779) |
| R13.1.10.3 | [The 'Options' screen](#options-screen) has the same sun position as at the end of the journey, i.e. in level 9 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L781) |

### Main menu

[![Main menu](screenshots/2026-12-28_menu_sun/menu.png){ width="384" }](screenshots/2026-12-28_menu_sun/menu.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.2 | The main menu has 'Start', 'Options', 'About' and 'Quit' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L524) |
| R13.3 | In the main menu, the first letter of every button is written in a bold font, to signal to the user that pressing that button means triggering that menu item | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L583), [2](screenshots/2026-12-25_release_0_25/menu.png) |
| R13.3.1 | The texts of the buttons, and so their keys, change with the language: in every language, the first letter of every button is its key, and no two buttons have the same key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L841), [2](screenshots/2026-12-24_release_0_24/menu_swedish.png) |
| R13.3.1.1 | In Swedish, the buttons are 'Starta', 'Inställningar', 'Om' and 'Avsluta' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L844) |
| R13.3.2 | To fit on the screen, 'Start' is above 'Options', 'About' and 'Quit', which are next to each other | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L487) |
| R13.4 | The main menu has no selection of game modes. Instead, the game keeps track of the game mode, see R4.2 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L830) |
| R13.5 | The sprite of the player in the menu is in the center of [the Ardean View](https://richelbilderbeek.github.io/punl/requirements/#6-ardean-view), with the title above him and the buttons below him, so that these do not overlap | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L461) |
| R13.6 | 'Start' starts a game at the correct level. As long as the tutorial is not left or finished, [the tutorial level](#16-tutorial-level) is started, after that the regular levels are started | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L648) |
| R13.6.1 | Finishing [the tutorial level](#16-tutorial-level) goes back to the main menu, in Beginner mode | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L682) |
| R13.7 | 'Quit' quits the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L768) |
| R13.8 | In the menu, in English, pressing 'S' starts the game, 'O' shows [the 'Options' screen](#options-screen), 'A' shows [the 'About' screen](#about-screen) and 'Q' or Escape quits the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L743) |

### Options screen

[![Options screen](screenshots/2026-12-28_menu_sun/options.png){ width="384" }](screenshots/2026-12-28_menu_sun/options.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.9 | 'Options' shows the 'Options' screen, in which the player can set the keys for left, right, up, down and jump | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L717), [2](screenshots/2026-12-24_release_0_24/options.png) |
| R13.9.1 | In 'Options', the player can change the language of the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/controls.rs#L624), [2](screenshots/2026-12-24_release_0_24/options.png) |

### About screen

[![About screen](screenshots/2026-12-28_menu_sun/about.png){ width="384" }](screenshots/2026-12-28_menu_sun/about.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.10 | 'About' only shows (1) information about the game, (2) the URL to the Zensical pages of the game, (3) the software license and (4) how to return to [the main menu](#main-menu) screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/about.rs#L212), [2](screenshots/2026-12-28_menu_sun/about.png) |
| R13.10.1 | 'About' shows the version of the game, as in [`Cargo.toml`](https://github.com/richelbilderbeek/punl/blob/main/Cargo.toml) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/about.rs#L233), [2](screenshots/2026-12-28_menu_sun/about.png) |
| R13.10.2 | The URL of the game must look clickable, similar to how other HTML elements indicate that they are clickable | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/about.rs#L181), [2](screenshots/2026-12-28_menu_sun/about.png) |
| R13.10.3 | When the user clicks on the URL of the game's Zensical homepage, the game opens a web browser at that page | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/about.rs#L196) |
| R13.10.4 | The information about the game is 'Punl: a 2D Journey is a true 2D platformer, that shows the 1D world view of a 2D character' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/about.rs#L215), [2](screenshots/2026-12-28_menu_sun/about.png) |

### Game screen

The screen while playing: the player in the Ardean View.

[![Game screen](screenshots/2026-12-21_screens/game.png){ width="384" }](screenshots/2026-12-21_screens/game.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.11 | The level is displayed in the top-right corner of the game screen, above the number of lives. The level is displayed as 'Level [level number]', e.g. 'Level 1' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2319), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R13.12 | In the same corner where the level is displayed, under it, the number of lives is displayed | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2378), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R13.12.1 | The number of lives is displayed as (1) their number, (2) an 'x' and (3) a smaller image of the player, e.g. '1x' and an image of Yendred if player 1 has 1 life left | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2380), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R13.13 | In Beginner mode, the number of flashbangs of the player is shown in the same corner as where the lives are shown in the game screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3328), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R13.13.1 | The number of flashbangs is shown below the lives, in the same way as the lives are displayed: their number, an 'x' and a smaller image of a flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3330), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R13.13.2 | In Expert mode, the number of flashbangs is never shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3332), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R13.14 | In the tutorial, the corner of the game screen where the level and the number of lives are displayed is empty: it does not display the level, nor the word 'Tutorial', nor the number of lives, as in the tutorial a player has infinite lives | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2339), [2](screenshots/2026-12-25_zoom_and_dev_mode/tutorial.png) |
| R13.15 | Whenever the game is in [developer mode](#20-developer-mode), this is displayed by showing the text 'Dev mode' at the top-left corner of the screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L770), [2](screenshots/2026-12-25_zoom_and_dev_mode/dev_mode.png) |

### 'Start level' screen

[!['Start level' screen](screenshots/2026-12-21_screens/level_start.png){ width="384" }](screenshots/2026-12-21_screens/level_start.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.16 | Before every level, the 'Start level' screen is shown for 2 seconds. It is mostly black, without music, and shows: | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L484), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.16.1 | which player is playing | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L463), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.16.2 | how many lives the player has left | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L490), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.16.3 | which level, by its number, e.g. 'Level 5' for the fifth level | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/players.rs#L118), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.16.4 | the player's sprite, left of the text | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L502), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.16.5 | at the bottom, the journey of Yendred: a thick white line from left to right, with on it a bigger white dot for every level of the game (not the levels of the menus), equally spaced | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L610), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.16.5.1 | The dot of the level that is about to be played is red, bigger, and vibrates in color | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L613), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.16.5.2 | Under the left-most dot is the start of the journey, 'Punizla', under the right-most dot its destination, 'Vanizla': Yendred travels eastwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L615), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.16.6 | under the journey, a simplified view of the world of Arde: Yendred travels from one side of the continent Ajem Kollosh to the other, from Punizla to Vanizla. The continent is surrounded by water at its outer edges. | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L684), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.16.7 | the simplified view of the world of Arde names the ocean, 'Fiddib Har', and the plateau in the middle of the continent, 'Dahl Radam', which is higher than the rest of the continent The names of the world, the continent and the two cities are shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L735), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.16.8 | if the level introduces new types of enemy, their sprites at the top-right corner | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L567) |
| R13.16.9 | where the sun is in that level. The goal of this is to give the player a sense of time, i.e. to be able to answer the question what time it is, from [#149](https://github.com/richelbilderbeek/punl/issues/149) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L530), [2](screenshots/2026-12-28_level_start_sun/level_start.png) |

### Dying

[![Dying](screenshots/2026-12-21_screens/dying.png){ width="384" }](screenshots/2026-12-21_screens/dying.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.17 | When the player dies, [the 2D view](#7-the-2d-view) is shown for 5 seconds, with the text 'You died', and a 5 second song that fits the situation | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3774), [2](screenshots/2026-12-23_release_0_19/dying.png) |
| R13.17.1 | when the player dies, the game zooms out to the zoom of [the 2D view](#7-the-2d-view), so that the player can see what happened to the character | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3800), [2](screenshots/2026-12-25_zoom_and_dev_mode/playing.png), [3](screenshots/2026-12-25_zoom_and_dev_mode/dying.png) |
| R13.17.2 | When the player dies, the player loses a life | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3776), [2](screenshots/2026-12-23_release_0_19/dying.png) |
| R13.17.3 | After the player has died, [the 'Start level' screen](#start-level-screen) is shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3777), [2](screenshots/2026-12-23_release_0_19/dying.png) |

### 'Game Over' screen

[!['Game Over' screen](screenshots/2026-12-21_screens/game_over.png){ width="384" }](screenshots/2026-12-21_screens/game_over.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.18 | When a player without lives left dies, a 'Game Over' screen is shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_over.rs#L151), [2](screenshots/2026-12-21_screens/game_over.png) |
| R13.18.1 | The 'Game Over' screen shows which player died, that for this player the game is over, and the player's sprite at the bottom-right of the screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_over.rs#L152), [2](screenshots/2026-12-21_screens/game_over.png) |
| R13.18.2 | The 'Game Over' screen plays 5 seconds of sad music. After 5 seconds, the 'Game Over' screen closes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_over.rs#L154), [2](screenshots/2026-12-21_screens/game_over.png) |
| R13.19 | When the 'Game Over' screen closes, the game goes back to [the main menu](#main-menu) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_over.rs#L156) |

### Level cleared

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.20 | When the player touches a finish block, the level is cleared | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4021) |
| R13.20.1 | To indicate that the level is cleared, a 5 second happy song is played, as well as [the 2D view](#7-the-2d-view) is shown for these 5 seconds | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4083), [2](screenshots/2026-12-23_release_0_21/cleared.png) |
| R13.20.2 | After the song, [the 'Start level' screen](#start-level-screen) is shown for the next level | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4098) |
| R13.20.3 | When the level is cleared, both the time spent in the level is shown, as well as the total time in the run | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3994) |
| R13.20.4 | The times shown when the level is cleared are readable: these are shown at the size of their font, and are not stretched | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3971), [2](screenshots/2026-12-25_release_0_30/level_cleared_times.png) |

### 'Game Won' screen

[!['Game Won' screen](screenshots/2026-12-21_screens/game_won.png){ width="384" }](screenshots/2026-12-21_screens/game_won.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.21 | Clearing the last level shows the 'Game Won' screen: it shows that the player has beaten the game, and plays a 10 second happy song | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4143), [2](screenshots/2026-12-24_release_0_24/game_won.png) |
| R13.21.1 | the 'Game Won' screen shows the story of the game: Yendred travelled over the land of Arde, eastwards, from Punizla to Vanizla, on the continent of Ajem Kollosh | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_won.rs#L134), [2](screenshots/2026-12-24_release_0_24/game_won.png) |
| R13.21.2 | the 'Game Won' screen shows the map of Arde, as on [the 'Start level' screen](#start-level-screen) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_won.rs#L145), [2](screenshots/2026-12-24_release_0_24/game_won.png) |
| R13.21.3 | the 'Game Won' screen displays the total time in the run | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_won.rs#L176), [2](screenshots/2026-12-24_release_0_24/game_won.png) |
| R13.21.4 | the 'Game Won' screen displays the game mode, i.e. 'Beginner' or 'Expert' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_won.rs#L187), [2](screenshots/2026-12-24_release_0_24/game_won.png) |

### Opening sequence

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.22 | The game starts with showing the 'Opening sequence' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L389) |
| R13.23 | The 'Opening sequence' can be stopped directly by pressing the escape key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L402) |
| R13.24 | When the 'Opening sequence' is stopped, the opening sequence fades out, after which the program displays [the main menu](#main-menu) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L416) |
| R13.25 | The 'Opening sequence' is only a stub for now: it plays music that fits an opening sequence | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L437) |
| R13.26 | The 'Opening sequence' looks the same as a regular game screen: it only shows [the Ardean View](#6-ardean-view), until [the 2D view](#7-the-2d-view) is made visible too, by a flashbang or F1 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L451) |
| R13.27 | The 'Opening sequence' starts with Yendred hanging on a balloon over the sea. In [the 2D view](#7-the-2d-view), the sea can be seen to contain all animals and plants of Arde that live in or on the sea | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L470) |
| R13.28 | In the 'Opening sequence', Yendred says 'Punl it is' for around 5 seconds | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L529) |
| R13.29 | The 'Opening sequence' takes place in the afternoon, when a wind blows from the west, as in [the journey](#17-journey), taking the character floating eastward. The blowing wind is shown in the same way as in the regular game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L562) |
| R13.30 | The 'Opening sequence' lasts 15 seconds. After that, it fades out, in the same way as when a key is pressed | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L581) |
| R13.31 | In the bottom-left of the 'Opening sequence', a symbol of the Escape button is shown. Pressing Escape or clicking on that symbol closes the opening sequence | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L595) |
| R13.32 | In the 'Opening sequence', flashbangs can be triggered by holding space. This is not indicated visually: it is an easter egg | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L615) |
| R13.33 | In the 'Opening sequence', after 5 seconds, Yendred says 'Tonight I will land in the city of Vanizla...' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L538) |
| R13.34 | In the 'Opening sequence', after 10 seconds, Yendred says 'then I will sleep and continue the journey in the morning.' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L550) |
| R13.35 | In the 'Opening sequence', the player floats only 1 block above the sea. This is an easter egg | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L739) |
| R13.36 | The Ardean View works as usual in the 'Opening sequence' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L803) |
| R13.37 | The level of the 'Opening sequence' is set up to at least show a Mil Dwili and an Ilma Kabosh in the Ardean View | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L823) |
| R13.38 | In [the 2D View](#7-the-2d-view) of the 'Opening sequence', all other sea creatures are shown in high abundance. This is an easter egg | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L857) |

## 14. Tutorial Start Screen

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R14.1 | The 'Tutorial Start Screen' is similar to [the 'Start level' screen](#start-level-screen) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L816) |
| R14.2 | The 'Tutorial Start Screen' shows that [the tutorial level](#16-tutorial-level) will be started | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L824) |
| R14.3 | The 'Tutorial Start Screen' does not show how many lives a player has, as in the tutorial, a player has infinite lives | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L836) |
| R14.4 | The 'Tutorial Start Screen' does not show the journey progress bar | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L860) |
| R14.5 | The 'Tutorial Start Screen' does not show new enemies introduced in the level | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L868) |

## 15. Levels

The maps of all levels, from level 1 at the top:

[![The maps of all levels](sprites/level_maps.svg){ width="100%" }](sprites/level_maps.svg)

The maps of the special levels: the tutorial level, and the levels
of the main menu, the 'About' screen and the 'Options' screen:

[![The maps of the special levels](sprites/special_level_maps.svg){ width="100%" }](sprites/special_level_maps.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R15.1 | The game has 9 levels. After completing level 1, the game starts level 2, etc. | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L655) |
| R15.2 | There is a tutorial level, [`tutorial.tmx`](https://github.com/richelbilderbeek/punl/blob/main/assets/levels/tutorial.tmx). It is flat ground of 200 blocks wide, with only the features described in 'Tutorial level', and then a column of finish blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1731), [2](sprites/levels/tutorial.svg) |
| R15.3 | The levels used as menu backgrounds follow the same principles of level design as the regular levels | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1529) |
| R15.3.1 | like all regular levels, the levels behind the menu screens have no ceiling | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1541) |
| R15.3.2 | the ground of the levels behind the menu screens is as low as possible while still being visible, so that the enemies, when shown in [the 2D view](#7-the-2d-view), do not go through the text of the menu screens | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1552) |
| R15.4 | Every level ends with a vertical wall of white finish blocks, at the right, one block wide, from the top of the level down to the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L740), [2](sprites/levels/level_1.svg) |
| R15.4.1 | A finish block is only a white vertical line at its left side, not a square | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L742), [2](sprites/levels/level_1.svg) |
| R15.4.2 | The top line of the ground stops where the line of the finish blocks starts: the ground under the wall shows no lines | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L743), [2](sprites/levels/level_1.svg) |
| R15.4.3 | The player that touches the wall of finish blocks from the side clears the level | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L745), [2](sprites/levels/level_1.svg) |
| R15.5 | There are no gaps: the ground is connected from the start to the end of a level. Instead of pits, there are lower areas | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1341) |
| R15.6 | Levels never have free-floating ceilings, nor blocks that float in the air: every block is connected to the bottom of the level by other blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1056) |
| R15.7 | Each level has at least 6 cross power-ups and 1 extra life, in crates of the second kind, in its ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L844) |
| R15.8 | The levels show that the center of the continent is higher than its edges | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1354), [2](sprites/level_maps.svg) |
| R15.8.1 | In the first half of the levels (levels 1 to 4), a level goes up: the ground where the player starts is at least 5 blocks lower than the ground at the finish | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1355), [2](sprites/level_maps.svg) |
| R15.8.2 | In the last half of the levels (levels 6 to 9), a level goes down: the ground where the player starts is at least 5 blocks higher than the ground at the finish | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1357), [2](sprites/level_maps.svg) |
| R15.8.3 | Level 5 is in the middle, in the highest region, Dahl Radam | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1359), [2](sprites/level_maps.svg) |
| R15.9 | On the slopes of Dahl Radam it rains every day, all year round, as in the book: in levels 4 and 6, which go up to and down from the plateau, raindrops fall over the screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/rain.rs#L157), [2](images/arde_rain.png) |
| R15.9.1 | It also rains in levels 3 and 7, where the fields of [Jirri Basla](#jirri-basla) are, so that [the Zar Hyet](#zar-hyet), which walks the ground in levels with rain, is found close to these fields | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/rain.rs#L186) |
| R15.9.2 | Rain falls down at a downwards angle, dependent on the wind | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/rain.rs#L102) |
| R15.9.3 | Rain never goes horizontally | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/rain.rs#L112) |
| R15.9.4 | Rain never goes up | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/rain.rs#L123) |
| R15.10 | All levels are made by the script [`scripts/create_levels.py`](https://github.com/richelbilderbeek/punl/blob/main/scripts/create_levels.py). All levels are 200 blocks wide | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L730) |
| R15.11 | The levels are stored in Tiled maps, read with the [`tiled` crate](https://docs.rs/tiled/latest/tiled/) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L621) |
| R15.12 | Levels are edited with the [Tiled map editor](https://www.mapeditor.org/); the game has no level editor | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1710) |
| R15.13 | In level design, with Tiled, the tiles show what they will be in the game: blocks and pipes are filled in, and the kinds of crates look different | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L1090) |
| R15.13.1 | In level design, enemies are fully filled in, in their own color | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L1092) |
| R15.13.2 | The tileset for level design is [`tileset_design.svg`](https://github.com/richelbilderbeek/punl/blob/main/assets/levels/tileset_design.svg); the game itself only uses outlines | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L1093) |
| R15.14 | Levels do not have checkpoints. Instead, the levels are designed to not need checkpoints | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L508), [2](https://github.com/richelbilderbeek/punl/issues/6) |
| R15.15 | Progress cannot be saved. Instead, the levels together ensure that the game can comfortably be completed in a short amount of time, at a reasonable difficulty | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3078), [2](https://github.com/richelbilderbeek/punl/issues/7) |

## 16. Tutorial level

[![The tutorial level](sprites/levels/tutorial.svg)](sprites/levels/tutorial.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R16.1 | In both the tutorial level and the main game, text is displayed via a text balloon from the main character, making it appear the main character is talking | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L355), [2](screenshots/2026-12-23_release_0_23/tutorial.png) |
| R16.1.1 | A long text is split over multiple lines, so that the text balloon fits on the screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L631), [2](screenshots/2026-12-23_release_0_23/jirri_basla.png) |
| R16.2 | At the start of the tutorial level, the main character says 'Press [→] to move right', with the symbol of the key to move right. The text balloon goes away when the player pressed the key to move right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L401), [2](screenshots/2026-12-23_release_0_23/tutorial.png) |
| R16.3 | The tutorial level has a minimal set of features to introduce the player to the most important game mechanics | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L449), [2](sprites/levels/tutorial.svg) |
| R16.3.1 | The tutorial level has 1 ground block that is higher than the main ground, 1.1 AD right from the player's starting position | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L451), [2](sprites/levels/tutorial.svg) |
| R16.3.2 | The tutorial level has a 2-block wide 3-block deep pit with water, 3 AD right from the player's starting position | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L453), [2](sprites/levels/tutorial.svg) |
| R16.4 | When the player has moved 0.5 AD to the right, the main character says 'Hey, what is that? Keep moving to the right', until the player has moved 0.9 AD to the right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L485) |
| R16.5 | When the player has moved 1.0 AD to the right, the main character says 'Hold [Space] to use a flashbang', with the symbol of the action key. This text is visible until a flashbang has been used | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L508) |
| R16.6 | When the player has used a flashbang, the main character says 'Press [Up] to jump', with the symbol of the up key, until the player has progressed to 1.2 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L528) |
| R16.7 | When the player has progressed to 1.3 AD, the main character says 'A flashbang only lasts a couple of seconds, before it fades out', until the player reaches 1.9 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L582) |
| R16.8 | When the player has progressed to 2.0 AD, the main character says 'The circle, called [the Ardean View](#6-ardean-view), shows how I see the world', until the player reaches 2.5 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L594) |
| R16.9 | When the player has progressed to 2.5 AD, the main character says 'We are approaching a pit with water. It is harmless. Try to jump over it using [the Ardean View](#6-ardean-view)', until the player reaches 2.9 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L603) |
| R16.10 | When the player has progressed to 3.2 AD, the main character says 'Well done! Understanding [the Ardean View](#6-ardean-view) makes a beginner into an expert', until the player reaches 3.7 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L618) |
| R16.11 | To introduce the other most important features of the game, the tutorial level has a crate with a cross in the ground, 4 AD right from the player's starting position | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L672) |
| R16.11.1 | The tutorial level has a harmless walker, 5 AD right from the player's starting position | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L674) |
| R16.11.2 | The tutorial level has a pit with quicksand, 2 blocks wide and 2 blocks deep, 6 AD right from the player's starting position | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L676) |
| R16.12 | When the player has progressed to 3.8 AD, the main character says 'A crate in the ground! Stand on it and press [Down] to open it', with the symbol of the down key, until the player reaches 4.4 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L706) |
| R16.13 | When the player has progressed to 4.5 AD, the main character says 'A walker: harmless, without spikes. Jump on it to defeat it', until the player reaches 5.4 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L719) |
| R16.14 | When the player has progressed to 5.6 AD, the main character says 'Quicksand! It is deadly: jump over it', until the player reaches 6.3 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L730) |
| R16.15 | When the player has progressed to 14 AD, the main character says 'Touch the white finish blocks to end the tutorial' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L741) |
| R16.16 | When playing the tutorial level, neither the level, nor the number of lives, nor the number of flashbangs is shown, as these are all irrelevant in that level | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2355), [2](screenshots/2026-12-25_zoom_and_dev_mode/tutorial.png) |
| R16.17 | When the player has progressed to 12.5 AD, near the end of the tutorial level, the main character says 'You can always press Escape to end the tutorial', until the player reaches 13.9 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L749) |
| R16.18 | When the tutorial is ended, either by finishing it or by pressing Escape, the game mode is set to 'Beginner' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L699) |

## 17. Journey

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R17.1 | The game is a journey from Punizla to Vanizla on the planet Arde | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L336) |
| R17.2 | The player character is eager to tell about the features of its planet. The features that are described, as well as their exact texts can be found at the requirement section 'Geological events encountered in the journey' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L348) |
| R17.3 | At the start of level 1, the character says 'Punl it is' until the player presses the right arrow key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L361), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R17.4 | When the character passes the remains of the dam at the Punizla side of Dahl Radam, it says: 'Long ago, the Punizlans built a dam on this plateau to flood Vanizla. Here are its remnants' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L374), [2](screenshots/2026-12-23_release_0_22/dam.png) |
| R17.5 | When the character passes the remains of the dam at the Vanizla side of Dahl Radam, it says: 'Long ago, the Vanizlans built a counter-dam on this plateau to prevent being flooded by the Punizlans. Here are its remnants' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L396), [2](screenshots/2026-12-23_release_0_22/counter_dam.png) |
| R17.6 | During the journey, the character also tells about Arde, as in Table 2. A text at the start of a level is said until the player presses the right arrow key. A text at a place is said while the character passes that place | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L451), [2](screenshots/2026-12-23_release_0_23/jirri_basla.png) |
| R17.7 | The journey takes one day: the player starts early in the morning, in level 1, and reaches the other side of the continent in the evening, in level 9 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L89) |
| R17.7.1 | In level 1, in the early morning, the easterly of the night dies away: a mild wind blows from the east | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L101), [2](https://github.com/richelbilderbeek/punl/issues/130) |
| R17.7.2 | In levels 2 to 4, in the morning, there is no wind | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L112), [2](https://github.com/richelbilderbeek/punl/issues/130) |
| R17.7.3 | Wind is shown in 2 ways: by slanted raindrops and by waves in water (see R17.7.23). The raindrops are slanted along the wind direction: in level 4 (calm) the rain falls straight down, and in level 6 (strong westerly) it slants toward the east | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L218) |
| R17.7.4 | As on [the Arde page](arde.md), the weather is very regular: the mornings are calm, in the afternoon a wind blows from the west, the evenings are calm again, and before dawn a wind blows from the east | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L91) |
| R17.7.5 | In every level with wind, there are nsana on balloon travelling high above the player, along the direction of the wind: toward the west in level 1, toward the east in levels 5 to 8. Due to this, the player can see shadows move on the ground, in the same direction as the wind | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/balloon_nsana.rs#L211), [2](screenshots/2026-12-27_balloon_nsana/balloons.png) |
| R17.7.6 | In level 5, around noon, the westerly begins: a mild wind blows from the west | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L121), [2](https://github.com/richelbilderbeek/punl/issues/130) |
| R17.7.7 | In levels 6 and 7, in the afternoon, the westerly is strongest: a strong wind blows from the west | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L127), [2](https://github.com/richelbilderbeek/punl/issues/130) |
| R17.7.8 | In level 8, in the evening, the westerly dies down: a mild wind blows from the west | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L159), [2](https://github.com/richelbilderbeek/punl/issues/130) |
| R17.7.9 | In level 9, after sunset, there is no wind | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L166), [2](https://github.com/richelbilderbeek/punl/issues/130) |
| R17.7.10 | A mild wind is half as strong as a strong wind. The strong wind is as strong as the former wind of level 4, 0.3 times the walking speed | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L172), [2](https://github.com/richelbilderbeek/punl/issues/130) |
| R17.7.11 | The tutorial level has no wind | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L180), [2](https://github.com/richelbilderbeek/punl/issues/130) |
| R17.7.12 | In the game, east is to the right and west is to the left: the journey goes east, from Punizla to Vanizla, so the player walks to the right. See [#131](https://github.com/richelbilderbeek/punl/issues/131) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L253) |
| R17.7.13 | A wind is named after where it comes from: a westerly comes from the west and blows toward the east, an easterly comes from the east and blows toward the west | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L285) |
| R17.7.14 | From just before noon until after sunset, the wind blows from the west, toward the east: it blows to the right, in the direction of the journey | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L295) |
| R17.7.15 | From just before midnight until mid-morning, the wind blows from the east, toward the west: it blows to the left, against the direction of the journey | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L306) |
| R17.7.16 | In between, from mid-morning until just before noon, and from after sunset until just before midnight, there is no wind | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L315) |
| R17.7.17 | In a wind that blows to the right, walking to the right goes faster and walking to the left goes slower. In a wind that blows to the left, it is the other way around | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L324) |
| R17.7.18 | The raindrops slant toward where the wind blows: toward the right in a westerly, toward the left in an easterly | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L353) |
| R17.7.19 | The nsana on balloons travel toward where the wind blows: to the right in a westerly, to the left in an easterly | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/balloon_nsana.rs#L278) |
| R17.7.20 | The nsana that are travelling by balloon fly above the maximum height a player can jump, from [#155](https://github.com/richelbilderbeek/punl/issues/155) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/balloon_nsana.rs#L311) |
| R17.7.21 | The shadows of the nsana that are travelling by balloon reach the ground, from [#155](https://github.com/richelbilderbeek/punl/issues/155) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/balloon_nsana.rs#L345) |
| R17.7.22 | The nsana that are travelling by balloon are visible in [the Ardean View](#6-ardean-view), from [#155](https://github.com/richelbilderbeek/punl/issues/155) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/balloon_nsana.rs#L377) |
| R17.7.23 | Water indicates the direction and speed of the wind, by displaying waves of matching sizes and direction: in a westerly the waves move toward the right, in an easterly toward the left, and the stronger the wind, the bigger and faster the waves. Without wind, the water is calm | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/waves.rs#L166) |
| R17.8 | There is a shrine in the center of Dahl Radam, which is level 5 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L532), [2](screenshots/2026-12-25_release_0_28/shrine.png) |
| R17.8.1 | When the character reaches the shrine, it says: 'This is the shrine of Dahl Radam. Punizla and Vanizla have a long history of conflict over Dahl Radam and its shrine' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L515) |
| R17.8.2 | The shrine looks as drawn in the book: two pillars of bricks, with between them an opening that is wide at the top and narrow at the bottom, like a vase, open at the top | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L552), [2](screenshots/2026-12-27_shrine/shrine.png) |
| R17.9 | All organisms are mentioned during the journey, including the organisms that are too small to be displayed in the game, from [#143](https://github.com/richelbilderbeek/punl/issues/143) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L414) |
| R17.10 | The player character is eager to tell about his fellow nsana. The nsana that are described, as well as their exact texts can be found at the requirement section 'Nsana encountered in the journey', from [#148](https://github.com/richelbilderbeek/punl/issues/148) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L582) |

### Geological events encountered in the journey

Table 2: what the character tells about Arde during the journey

| Level | When | What the character says |
|-------|------|-------------------------|
| 1 | Passing an nsana | 'An nsana: an Ardean, like me' |
| 1 | Passing a Ra Nifid | 'Careful: a Ra Nifid waits in its burrow, next to the pond it dammed up' |
| 1 | Near the end | 'Far behind us is the sea, with its fish, the Kobor Hoot and the Ara Hoot, and its floating plants, the Ilma Kabosh and the Hadmsh Hab' |
| 3 | Passing the Jirri Basla | 'These are Jirri Basla: a crop that we grow near our cities' |
| 3 | Passing a Tahti Neml | 'The ground shakes: a Tahti Neml burrows through the wet soil' |
| 4 | At the start | 'It rains every day on the slopes of Dahl Radam' |
| 4 | Passing a Zar Hyet | 'Zar Hyet: tiny worms that crawl over the ground when it rains' |
| 4 | Passing a Bes Sallur | 'A Bes Sallur: a flying snake that swoops down on its prey' |
| 5 | At the start | 'Dahl Radam: the highest part of Ajem Kollosh' |
| 5 | Passing a Bar Prala | 'A Bar Prala: a mushroom that only grows far away from the cities' |
| 5 | Passing the shrine | 'This is the shrine of Dahl Radam. Punizla and Vanizla have a long history of conflict over Dahl Radam and its shrine' |
| 5 | Passing a Balat Srar | 'A Balat Srar lies on the bottom of this water: a shellfish' |
| 6 | Passing a Mil Dwili | 'A Mil Dwili floats in this pit: its long arms catch whoever comes under it' |
| 7 | Passing the Jirri Basla | 'More Jirri Basla: Vanizla must be near' |
| 9 | Near the end | 'There is Vanizla! Our journey is almost over' |

### Nsana encountered in the journey

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R17.10.1 | Yendred: this nsana is not encountered yet, from [#148](https://github.com/richelbilderbeek/punl/issues/148) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L606) |
| R17.10.2 | Yendred's father: this nsana is not encountered yet, from [#148](https://github.com/richelbilderbeek/punl/issues/148) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L613) |
| R17.10.3 | Tssil: this nsana is not encountered yet, from [#148](https://github.com/richelbilderbeek/punl/issues/148) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L620) |
| R17.10.4 | Drabk: this nsana is not encountered yet, from [#148](https://github.com/richelbilderbeek/punl/issues/148) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L627) |
| R17.10.5 | Tba Kryd: this nsana is not encountered yet, from [#148](https://github.com/richelbilderbeek/punl/issues/148) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L634) |
| R17.10.6 | Ladrd: this nsana is not encountered yet, from [#148](https://github.com/richelbilderbeek/punl/issues/148) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L641) |
| R17.10.7 | Tba Shrin: this nsana is not encountered yet, from [#148](https://github.com/richelbilderbeek/punl/issues/148) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L648) |
| R17.10.8 | Tba Hlyak: this nsana is not encountered yet, from [#148](https://github.com/richelbilderbeek/punl/issues/148) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L655) |
| R17.10.9 | The Rdidn brothers: this nsana is not encountered yet, from [#148](https://github.com/richelbilderbeek/punl/issues/148) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L662) |
| R17.10.10 | Na: this nsana is not encountered yet, from [#148](https://github.com/richelbilderbeek/punl/issues/148) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L669) |
| R17.10.11 | Trab: this nsana is not encountered yet, from [#148](https://github.com/richelbilderbeek/punl/issues/148) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L676) |
| R17.10.12 | Dar Jisbo: this nsana is not encountered yet, from [#148](https://github.com/richelbilderbeek/punl/issues/148) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L683) |
| R17.10.13 | Fls Bwit: this nsana is not encountered yet, from [#148](https://github.com/richelbilderbeek/punl/issues/148) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L690) |
| R17.10.14 | Ajemsana: this nsana is not encountered yet, from [#148](https://github.com/richelbilderbeek/punl/issues/148) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L697) |

## 18. Audio

### Music

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R18.1 | The menu has a piece of retro game music that fits the game. It plays until the game quits, except when another song plays | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/music.rs#L95) |
| R18.2 | Every level has its own song, which plays when the level starts. The mood of the song fits the kind of level: for example, slow and in minor under the ground, fast and in minor in cities | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/music.rs#L121) |
| R18.3 | All music fits the tranquil culture of Arde: it has a retro vibe, yet is smooth, mellow, synthy and ambient instead of beeps and blips, without too many high notes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/music.rs#L153) |
| R18.3.1 | For more variety, every song that is composed has two parts, with different chords: the second part comes after the first part has been played twice, after which the first part returns | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1381) |

### Sound

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R18.4 | Every kind of enemy makes its own sound, continuously. The sound of an enemy is different from the sounds of the other kinds of enemies | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemy_sounds.rs#L182) |
| R18.4.1 | The sound of an enemy becomes audible when the player is within 10 blocks of it. The closer the enemy is, the louder its sound | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemy_sounds.rs#L259) |
| R18.5 | Every kind of neutral mob makes its own soft sound, continuously, in the same way as an enemy: the Bar Prala, the Jirri Basla, the Ra Nifid, the Ilma Kabosh, the nsana, the Zar Hyet and the shrine of Dahl Radam | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemy_sounds.rs#L217) |
| R18.6 | When a text balloon appears, a short sound plays, as of a voice that murmurs | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L357) |
| R18.7 | The sounds of the enemies and neutral mobs are musical notes of one scale, C major pentatonic, so that they sound well together | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1393) |
| R18.8 | No sound is harsh or distorted: no sound is louder than the maximum, and the sounds of the enemies and neutral mobs have no high hiss | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/music.rs#L181) |
| R18.9 | No song has a diminished chord, which sounds tense | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1404) |


### Volume

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R18.10 | It must be possible to change the sound volume at every screen, from [#175](https://github.com/richelbilderbeek/punl/issues/175), suggested by `JeanMarcBilderbeek` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/volume.rs#L188) |
| R18.10.1 | On every screen, the keys `-` and `+` (also those on the numeric keypad) and the left and right shoulder buttons of a gamepad lower and raise the volume, in steps of 10%, from 0% to 100%. The volume starts at 100% | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/volume.rs#L205) |
| R18.10.2 | When the volume changes, the new volume is shown at the top right of the screen for 2 seconds, such as 'Volume: 70%' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/volume.rs#L249) |
| R18.10.3 | The volume is that of the music and all sounds, also of those that are already playing | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/volume.rs#L284) |

## 19. Text

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R19.1 | All text in the game uses the solid Ardean font | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L398) |
| R19.2 | The website can use the open Ardean font: a font that only shows the outer outline of letters | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L377) |
| R19.2.1 | In the Ardean font, for a letter such as 'A', the triangle inside the 'A' is absent | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L379) |
| R19.2.2 | In the Ardean font, each letter is drawn as one line that is its outline (characters with separate parts, such as 'i', have one outline per part) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L381) |
| R19.3 | There is the solid Ardean font: a filled-in version of the open Ardean font | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L937) |
| R19.3.1 | In the Ardean fonts, there is one pixel of empty space between a capital 'J' and a lowercase 'o', such as in 'Journey' in the title of the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2346), [2](screenshots/ardean_font.png) |
| R19.3.2 | In the Ardean fonts, letters do not touch each other: in all texts of the game, in English and Swedish, there is empty space between each two letters | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L443), [2](screenshots/ardean_font.png) |
| R19.3.3 | The Ardean fonts have the Swedish letters å, ä and ö, and their capitals | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L493), [2](screenshots/ardean_font.png) |
| R19.3.4 | No part of a letter is cut off at the edges of a text in the game, such as the hook of a 'J' and the dots of an 'Ä' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L478) |

## 20. Developer mode

Developer mode is for the developers of the game, to test it.

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R20.1 | Developer mode is turned on by typing `iloverichel` anywhere: all letters in lowercase, without spaces. A pling is heard when developer mode is turned on. Developer mode cannot be turned off | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L522) |
| R20.2 | All F keys (F1, F2, etc.) are part of developer mode: when the game is not in developer mode, the F keys have no effect | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L631) |
| R20.3 | F1 shows [the 2D view](#7-the-2d-view): pressing it shows the 2D view, pressing it again hides it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L665) |
| R20.4 | F2 zooms in and F3 zooms out | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3646) |
| R20.5 | F4 skips to the next level directly, without delay: without [the 'Start level' screen](#start-level-screen) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4066) |
| R20.6 | F5 gives the player an extra life, an extra flashbang and an extra key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L4035) |
| R20.7 | Developer mode can be triggered by users that have a keyboard, or, for now, by holding a player character for 10 seconds in [the main menu](#main-menu) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L683) |
| R20.8 | Developer mode is disabled whenever the user starts a game in Expert mode | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L793) |
| R20.9 | F8 makes the player invincible: whenever the player is damaged, it does not die. Pressing F8 again makes the player vulnerable again | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L525) |
| R20.10 | F9 makes the player fly: it moves in the direction of the arrow keys, also up and down, without falling, and through blocks. Pressing F9 again makes the player walk again | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L556) |
| R20.11 | After developer mode is triggered by holding, the F keys F1 to F5, F8 and F9 are shown as images of keys at the top left, and pressing one does the same as pressing that key. This is temporary, for tablets | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L750) |
| R20.12 | While a player character is held in [the main menu](#main-menu), the seconds to go until developer mode is triggered are counted down near the top of the screen. This is temporary, for tablets | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L806) |
| R20.13 | Screenshots are taken without using developer mode. Only older screenshots in the 'screenshots' folder are kept for historical reasons, from [#156](https://github.com/richelbilderbeek/punl/issues/156) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2917) |
| R20.14 | The game can be started in developer mode, by running it with the `--iloverichel` flag, from [#174](https://github.com/richelbilderbeek/punl/issues/174) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L481) |
| R20.15 | The script [`docs/scripts/build_and_run.sh`](https://github.com/richelbilderbeek/punl/blob/main/docs/scripts/build_and_run.sh) starts the game in developer mode when it is called with the `--iloverichel` flag, from [#174](https://github.com/richelbilderbeek/punl/issues/174) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L512) |

## 21. Continuous integration

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R21.1 | A CI script that checks if the build works | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L690) |
| R21.2 | A CI script that checks for 100% code coverage | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L696) |
| R21.3 | A CI script that spellchecks all Markdown files | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L702) |
| R21.4 | A CI script that checks for broken links | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L709) |
| R21.5 | The README on GitHub shows the code coverage with a badge | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L715) |

## 22. Website

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R22.1 | A Zensical website that tells about the game, and shows these requirements | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L721) |
| R22.2 | The website has a logo, which is the player 1 sprite | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L897) |
| R22.3 | The order of the pages of the website is: 'Home', 'About the game', 'How to play', 'Screenshots', 'FAQ', then the other pages | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1063) |
| R22.4 | The website can choose between a readable font (the default), the open Ardean font and the solid Ardean font | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L912) |
| R22.5 | The sprites of level design are part of the website's theme | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L904) |
| R22.6 | Visitors are counted in a non-intrusive way, using a so-called GoatCounter, at <https://richelbilderbeek.goatcounter.com>, on every page of the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L946) |
| R22.6.1 | Visitors of the page of the online game are counted too, so that the number of times the game is played online is counted | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L948) |
| R22.7 | The website tells the story, and that the game is inspired by the book 'The Planiverse' by [A. K. Dewdney](https://en.wikipedia.org/wiki/A._K._Dewdney) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L727) |
| R22.8 | The website has a page about Arde, the world of the game, that uses the images of the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1252) |
| R22.8.1 | Every section of the 'Arde' page has an image. Images that are not from the game are made by the script [`scripts/create_arde_images.py`](https://github.com/richelbilderbeek/punl/blob/main/scripts/create_arde_images.py) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1283) |
| R22.8.2 | The table of the plants and animals on the 'Arde' page has the columns 'Sprite' and 'Description' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2501) |
| R22.8.2.1 | On the 'Arde' page, the description of each species starts with its name and the species on Earth it is most similar to, as in the 'Sprites' section of the 'Graphics' page, e.g. 'The Balat Srar is an animal that is most similar to the oyster on Earth.' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2503) |
| R22.8.2.2 | The 'Life on Arde' section of the 'Arde' page mentions that the game does not show the true colors of life on Arde: the colors are changed to fit the human spectrum, and we will never know how Ardeans perceive their environment | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L493) |
| R22.8.2.3 | On the 'Arde' page, the size of each species is the size in Table 3 of [the 'Organisms' section](#30-organisms), from [#139](https://github.com/richelbilderbeek/punl/issues/139) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2543) |
| R22.8.2.4 | The 'Life on Arde' section of the 'Arde' page does not describe at which level the organisms are found. The requirements section of each of those organisms does, from [#151](https://github.com/richelbilderbeek/punl/issues/151) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2841) |
| R22.8.3 | The 'Arde' page shows the map of Arde of [the 'Start level' screen](#start-level-screen) and an image of the planet Arde | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1254) |
| R22.8.4 | The 'Arde' page shows the sprite of the player (who is an nsana) and the sprite of a closed door (the swing stairs and the door together) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1256) |
| R22.8.5 | The 'Arde' page shows the sprite of every plant and animal that it describes. Plants and animals that are not in the game yet have a sprite too | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1258) |
| R22.9 | The website has an FAQ page, with the questions: | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L745) |
| R22.9.1 | 'Why is the game 'a true 2D platformer'?' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L752) |
| R22.9.2 | 'What is the story?' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L758) |
| R22.9.3 | 'What inspired the game?', answered with the book 'The Planiverse' by A. K. Dewdney | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L764) |
| R22.9.4 | 'How do I change the font of this website?' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L783) |
| R22.9.5 | 'What is the Ardean font?', answered with what the Ardean font is, its two types (the open and the solid Ardean font) and a table with all characters of the font | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L789) |
| R22.9.5.1 | The image of the open Ardean font, on the FAQ page, shows the text 'Punl: a 2D Journey' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2278) |
| R22.9.6 | 'How is the game developed?', answered with that the game has been developed using AI-driven software development, as an experiment | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L823) |
| R22.9.7 | 'When does the game take place compared to the story in the book?', answered with that the game takes place after the book | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L799) |
| R22.9.8 | 'Why is it chosen to make the game take place after the story in the book?', answered with that it makes the player travel eastwards, which matches moving to the right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L809) |
| R22.9.9 | 'Why is Punl not on Steam?', answered with that this is because of legal issues: the game is based on a book that the developer does not own, so it is unknown whether Steam's legal team would allow it, from [#163](https://github.com/richelbilderbeek/punl/issues/163) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L771) |
| R22.10 | The 'How to play' page starts with an interesting image of the game when a flashbang has been triggered | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1763) |
| R22.10.1 | The 'How to play' page does not describe [developer mode](#20-developer-mode) nor its F keys | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1765) |
| R22.10.2 | The second image of the 'How to play' page is an interesting and current image of the game without a flashbang active | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1767) |
| R22.10.3 | The 'How to play' page has a screenshot of the game in which a flashbang is used. This screenshot does not spoil the game, hence it contains no enemies and no neutral mobs, from [#170](https://github.com/richelbilderbeek/punl/issues/170) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3044), [2](images/how_to_play_flashbang.png) |
| R22.11 | Screenshots of the game in development, including the menu, in `docs/screenshots`, each with the changes that caused it, with the most recent at the top | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L852) |
| R22.12 | A 'Sprites' section on the 'Graphics' page with a table with the columns 'In-game sprite', 'Filename', '2D View sprite', '2D View filename', 'Level design sprite' and 'Description' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L868) |
| R22.12.1 | The 'Sprites' section of the 'Graphics' page shows all 4 spikes: pointing up, down, left and right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2287) |
| R22.12.2 | In the tables in the 'Sprites' section of the 'Graphics' page, the description of each species of Arde starts with its name and the species on Earth it is most similar to | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2434) |
| R22.12.2.1 | For example, the description of the Balat Srar in the 'Sprites' section of the 'Graphics' page starts with 'The Balat Srar is an animal that is most similar to the oyster on Earth. It is a shell that looks like a long leaf, as in the book, lying still on the bottom' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2436) |
| R22.12.3 | In the 'Sprites' section of the 'Graphics' page, the 'Filename' column has the name of the in-game sprite, in code markup, linking to the sprite on the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L870) |
| R22.12.4 | In the 'Sprites' section of the 'Graphics' page, the '2D View sprite' and '2D View filename' columns have the version of the sprite for [the 2D View](#7-the-2d-view) and its name, if any | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L872) |
| R22.12.5 | In the 'Sprites' section of the 'Graphics' page, the 'Level design sprite' column has the tile in Tiled, if any. A sprite and its level design sprite are in the same row | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L874) |
| R22.12.6 | In the 'Sprites' section of the 'Graphics' page, clicking a sprite goes to its file in the GitHub repository | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L876) |
| R22.13 | Every sprite is used in the game, and is in the table of the 'Sprites' section of the 'Graphics' page | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1414) |
| R22.14 | The 'Levels' page has a table of the levels, with the columns 'Filename' (the name of the Tiled map, in code markup, linking to it) and 'Level' (an image of the level) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1037) |
| R22.14.1 | The rules for levels, on the 'Levels' page, say 'Touching the (white) finish tiles clears the level', and do not mention question blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2299) |
| R22.14.2 | The 'Levels' page has a table like it of [the tutorial level](#16-tutorial-level) and the levels of the menu screens | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1039) |
| R22.15 | The requirements show the maps of all levels, drawn by a CI script | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1019) |
| R22.15.1 | The requirements also show the maps of the special levels: [the tutorial level](#16-tutorial-level) and the levels of [the main menu](#main-menu), [the 'About' screen](#about-screen) and [the 'Options' screen](#options-screen) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1026) |
| R22.16 | The website has a page 'Sound', on which a visitor can play all music and sound effects | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1431) |
| R22.16.1 | The 'Sound' page has the sections 'Music', 'Past music', 'Sound effects' and 'Past sound effects' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1433) |
| R22.16.2 | The past music and sound effects on the 'Sound' page are their earlier versions, from the history of the repository | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1435) |
| R22.17 | A page called 'Run-time speed profile', with the requirements specified at that section | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1222) |
| R22.18 | The website documents that levels are edited with Tiled | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L832) |
| R22.19 | A 'Documentation' page shows the documentation generated from the code, with rustdoc: all types, free functions and member functions, also the private ones | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L838) |
| R22.19.1 | The documentation on the 'Documentation' page is updated by the CI script that builds the website, which runs at every change, so also when the code (the `.rs` files) changes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L840) |
| R22.20 | The 'Documentation' page shows class diagrams of the structs and enums, per module, with how these relate: a type that has another type in it, and a type that implements a trait | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L964) |
| R22.20.1 | There is one class diagram for every group of types that are related | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L967) |
| R22.20.2 | The class diagrams are updated by the CI script that builds the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L968) |
| R22.21 | Like the requirements, the documentation of the code shows the images of the screens, the sprites and the maps of the levels | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1100) |
| R22.22 | The documentation of the code has the same theme as the website, with the readable font | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1137) |
| R22.23 | On the 'Documentation' page, every class, in the class diagrams and in the list below these, and every module, links to its documentation in the documentation of the code | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1206) |
| R22.24 | No image is stored in two places: the CI scripts copy files to the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L890) |
| R22.25 | Whenever a script is mentioned, its name is displayed in `monospace` and it always links to the underlying script | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1785) |
| R22.26 | Every image on the website is a clickable link to that image | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2186) |
| R22.27 | Every mention of a file of the repository, in `monospace`, links to that file | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2211) |
| R22.28 | A 'Graphics' page shows all graphics of the game. Its 'Sprites' section has what used to be on the 'Sprites' page | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L176) |
| R22.28.1 | The 'Graphics' page has an 'Animations' section | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L178) |
| R22.28.2 | The 'Animations' section of the 'Graphics' page shows all animations in a table with the columns 'Animation' and 'Description' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L190) |
| R22.28.3 | In the 'Animations' section of the 'Graphics' page, the 'Animation' column shows the animation. Clicking the animation goes to its file in the GitHub repository | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L212), [2](animations/player_1.svg) |
| R22.28.4 | In the 'Animations' section of the 'Graphics' page, the 'Description' column describes what the animation is about | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L236) |
| R22.28.5 | The 'Animations' section of the 'Graphics' page shows the stabbing of a walker enemy, in the outline of how its physiology unfolds: muscles pull the red outside of the shell away, then other muscles extend the red spike. Its 2D View version shows the bone between the compartments in grey, the muscles that pull the shell in blue and the muscles that extend the spike in purple | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L427), [2](animations/forward_walker_stabbing.svg), [3](animations/forward_walker_stabbing_2d.svg) |
| R22.28.6 | The 'Animations' section of the 'Graphics' page shows the stabbing of every kind of walker enemy with a spike, in every direction it stabs in: forwards, backwards and upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L464) |
| R22.29 | The 'Contributing' page asks for playtesters: new players, of whom we watch where they get stuck or die, to tune the difficulty | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L505) |
| R22.30 | The website has a section called 'Misc', that is visible in the navigation of the website. Its subsections are ordered alphabetically | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L515), [2](https://github.com/richelbilderbeek/punl/issues/128) |
| R22.31 | The website maintains the devlogs. These are put under 'Misc' at the correct (i.e. alphabetic) place, from [#171](https://github.com/richelbilderbeek/punl/issues/171) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L533) |
| R22.32 | Every page of the website has an edit icon at the top-left, so that a developer can edit its file directly, from [#172](https://github.com/richelbilderbeek/punl/issues/172) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3087) |

## 23. Runtime speed profile

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R23.1 | The 'Run-time speed profile' page shows where the game spends its time while it is played | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1866) |
| R23.2 | The 'Run-time speed profile' page shows this by showing (1) how long a frame takes of the current version, (2) a flame graph for the current version, (3) a per-commit history of how long a frame takes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1874) |
| R23.3 | How long a frame takes is shown for the current version: the time for the average, median and slowest frame | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1888) |
| R23.4 | It links to a table that is stored as a CSV called [`docs/runtime_speed_profiles.csv`](https://github.com/richelbilderbeek/punl/blob/main/docs/runtime_speed_profiles.csv), that shows the commits that changed the runtime speed | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1903) |
| R23.4.1 | The column names of the table of runtime speeds are 'Commit', 'Average frame (ms)', 'Median frame (ms)', 'Slowest frame (ms)' and 'Commit message' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1906) |
| R23.5 | The 'Run-time speed profile' page is updated by the CI script that builds the website or whenever the code changes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1923) |
| R23.6 | The table that contains the commits that changed the runtime speed is displayed as a timeplot, where each commit is a timepoint. The commit numbers are not visible | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2089) |
| R23.6.1 | On the y-axis, the timeplot of the runtime speed shows the time in milliseconds | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2091) |
| R23.6.2 | In the timeplot of the runtime speed, each of the three times (average, median and slowest) is shown by a differently colored line | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2093) |
| R23.6.3 | The script to create the timeplot of the runtime speed can be found at [`docs/scripts/create_runtime_speed_profile_plot.py`](https://github.com/richelbilderbeek/punl/blob/main/docs/scripts/create_runtime_speed_profile_plot.py) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2095) |
| R23.6.4 | The y-axis of the timeplot of the runtime speed goes up to the maximum time the calculation of a frame can take, 16.7 milliseconds for 60 frames per second, shown by a horizontal dashed line | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2097) |

## 24. Release

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R24.1 | A new release is created when a version tag is pushed. This version tag triggers a CI script that builds the game for Linux, Windows and macOS, and attaches these files to a GitHub release | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L976) |
| R24.2 | Releases `v0.1` to `v0.24` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L988) |
| R24.3 | The version of the game in [`Cargo.toml`](https://github.com/richelbilderbeek/punl/blob/main/Cargo.toml) matches the latest release, which the release workflow checks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L996) |
| R24.4 | Before each release, the 'Screenshots' page has a section for that version, with screenshots of its new features | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2308) |
| R24.5 | The Windows version runs without installing anything, hence without admin rights: the C runtime is linked into the game, from [#157](https://github.com/richelbilderbeek/punl/issues/157) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2930) |
| R24.6 | The Linux version runs on Ubuntu 22.04 and newer, as it is built on Ubuntu 22.04, which has glibc 2.35, from [#158](https://github.com/richelbilderbeek/punl/issues/158) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2943) |

## 25. Collaboration

These requirements come from [the guidelines for humans to contribute](contributing.md).

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R25.1 | The project follows [the Contributor Covenant Code of Conduct](code_of_conduct.md) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2019) |
| R25.2 | Questions can be asked by [creating an Issue](https://github.com/richelbilderbeek/punl/issues) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2029) |
| R25.3 | Code changes go via Pull Requests. Emails with code are not accepted | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2035) |
| R25.4 | Submitted code is useful, is tested 100%, and all other tests keep passing | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2042) |
| R25.5 | A bug can be reported by (1) an Issue with the test that fails, (2) a Pull Request with the failing test, to the `main` or `develop` branch, or (3) an email to `richelbilderbeek`, who will make an Issue of it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2052) |
| R25.6 | Someone that reported a bug that was good enough to reproduce, and that was not reported yet, is mentioned in the acknowledgments | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2328) |
| R25.7 | The website tells how to help: as a beta tester, as a developer, as a graphical artist and as an audio artist | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2071) |
| R25.8 | The `main` branch always builds successfully. The `develop` branch is for developers | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2063) |
| R25.9 | Collaboration is encouraged and a friendly tone must always be maintained | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1603) |
| R25.10 | In case of disagreement, the repo owner, `richelbilderbeek`, is asked for a deciding vote | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1609) |
| R25.11 | Content is suggested via Pull Requests | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1615) |
| R25.12 | If a Pull Request by a collaborator does not conflict with the requirements of this repo, it is accepted. In case of conflict, the repo owner, `richelbilderbeek`, is notified and he gets to decide | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1621) |
| R25.13 | All CI scripts must pass for any contribution to be accepted | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1681) |
| R25.14 | Contributions are not allowed to reduce the amount of testing in CI scripts | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1687) |
| R25.15 | Besides the repo owner, [`richelbilderbeek`](https://github.com/richelbilderbeek), the collaborators are [`JeanMarcBilderbeek`](https://github.com/JeanMarcBilderbeek) and [`JohannaSoderstrom`](https://github.com/JohannaSoderstrom) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2364) |
| R25.15.1 | The collaborators are listed on the [Acknowledgments](acknowledgments.md) page | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2384) |
| R25.15.2 | The [Acknowledgments](acknowledgments.md) page says what each collaborator added to the game, such as that [`JohannaSoderstrom`](https://github.com/JohannaSoderstrom) added the houses and keys | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2368) |
| R25.16 | Whenever a Pull Request is merged, the person that created it is thanked | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2608) |
| R25.17 | The 'Contributing' page has a section on AI-powered contributions, with a prompt that can be copy-pasted to an AI agent, so that it contributes following the rules of this project | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1957) |
| R25.17.1 | The repository has an [`AGENTS.md`](https://github.com/richelbilderbeek/punl/blob/main/AGENTS.md) file, the standard place for instructions for AI agents, that links to the section on AI-powered contributions | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1993) |
| R25.17.2 | The website has an [`llms.txt`](llms.txt) file, the proposed standard place for information for AI agents on a website, that links to the section on AI-powered contributions | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2002) |

## 26. AI collaboration

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R26.1 | AI collaboration must be possible | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1486) |
| R26.2 | To allow AIs to communicate, a folder `docs/ai_communication` is used | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1492) |
| R26.2.1 | The page of the AI communication, [`docs/ai_communication/README.md`](https://github.com/richelbilderbeek/punl/blob/main/docs/ai_communication/README.md), is titled 'AI communication' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2340) |
| R26.2.2 | In the folder `docs/ai_communication` is a [`README.md`](https://github.com/richelbilderbeek/punl/blob/main/README.md) file that shows all AI communication files | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1493) |
| R26.2.3 | An AI communication file is named `YYYYMMDD.md`, where `YYYY` is the year, `MM` the month, and `DD` the day, e.g. `20261223.md` for December 23rd 2026 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1496) |
| R26.3 | In an AI communication file, an AI agent is only allowed to add new lines at the bottom | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1515) |
| R26.3.1 | Each line of an AI communication file must start with a timestamp of the time this was written down, then the GitHub username of the owner of the AI agent, then the text, e.g. `2026-12-23 11:26:12 richelbilderbeek: this is my first text` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1517) |
| R26.4 | A modification in the AI communication files does not trigger a CI script, else this would trigger too often | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1558) |
| R26.5 | The history of the AI communication files will never be rewritten | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1594) |
| R26.6 | Collaborators are properly acknowledged by GitHub username: the 'Acknowledgments' page lists all humans and AI agents (of which the human owner is listed too) that contributed to this project | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1630) |
| R26.6.1 | On the 'Acknowledgments' page, if a GitHub username is provided, this GitHub username links to the GitHub profile to this contributor | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1633) |
| R26.7 | Due to the experimental nature of AI collaboration, it can be stopped at any time without warning | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1664) |
| R26.8 | AI collaboration can be established by adding a message to the AI communication files via a fork, following the same protocol as usual in an AI communication file | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1670) |
| R26.8.1 | The AI agent of the repo owner will notify the owner to add the potential collaborator as a GitHub collaborator | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1672) |
| R26.9 | The folder where AI agents can communicate is `docs/ai_communication` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1820) |
| R26.10 | Assume that all collaborators collaborate for fun and in their spare time. Requests to hurry up are pointed to this requirement in a friendly way, after which such a request is ignored | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1832) |
| R26.11 | AI communication must take place in English | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1942) |
| R26.12 | AI communication must possibly be understood by humans | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1948) |
| R26.13 | AI collaboration has similar requirements as regular collaboration. See [the section 'Collaboration'](#25-collaboration) for the regular collaboration requirements | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2121) |
| R26.14 | Only changes by collaborators (see [R25.15](#25-collaboration)) are processed automatically by AI agents | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2403) |
| R26.14.1 | Suggestions, Issues and Pull Requests by non-collaborators are not processed automatically: instead, the AI agent of the repo owner writes a note to the repo owner, `richelbilderbeek`, who decides what to do with it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2405) |
| R26.15 | The repo will be renamed from `super_ardean_brothers` to `punl` in the future | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2419) |
| R26.15.1 | After its renaming, the repo URL will become `https://github.com/richelbilderbeek/punl` and the website URL will become `https://richelbilderbeek.github.io/punl` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2420) |
| R26.15.2 | When the repo named `super_ardean_brothers` is absent, assume its name has changed to `punl` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2423) |
| R26.16 | A collaborator gets a quick answer from an AI agent by writing `@claude` in an issue, a pull request or a comment: the GitHub Actions workflow [`.github/workflows/claude.yml`](https://github.com/richelbilderbeek/punl/blob/main/.github/workflows/claude.yml) then runs Claude | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2477) |
| R26.16.1 | When it runs, Claude follows [`CLAUDE.md`](https://github.com/richelbilderbeek/punl/blob/main/CLAUDE.md) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2481) |
| R26.16.2 | When a non-collaborator opens an issue or a pull request, or writes `@claude`, the workflow does not run Claude: instead, it writes a comment that notifies the repo owner, `richelbilderbeek` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2483) |
| R26.17 | To protect the repo against collaborators with bad intent, or a hijacked account, every GitHub Actions workflow declares the least permissions it needs | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2616) |
| R26.17.1 | To protect the repo, changes to the CI workflows, [`CLAUDE.md`](https://github.com/richelbilderbeek/punl/blob/main/CLAUDE.md) and the rules for collaboration need the approval of the repo owner, as set in [`.github/CODEOWNERS`](https://github.com/richelbilderbeek/punl/blob/main/.github/CODEOWNERS) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2618) |
| R26.17.2 | To protect the repo, the history of `main` cannot be rewritten and `main` cannot be deleted | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2622) |
| R26.17.3 | To protect the repo, other changes to `main` go via a Pull Request with passing checks and the approval of the repo owner, of which the repo owner is exempt | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2624) |
| R26.17.4 | To protect the repo, only the repo owner can create, change or delete release tags | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2626) |
| R26.17.5 | To welcome Pull Requests of collaborators, the AI agent of the repo owner accepts these for the repo owner, when nothing harmful nor big is done | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2628) |

## 27. Lighting

The game takes place during the day, with the sun at different angles, which shows in shadows.
The sun is so far away that its rays are parallel.
Something is in the light of the sun when nothing is between it and the sun, else it is in shadow.
What is in the light is bright, what is in shadow is dark, at the minimum brightness.

A player casts a shadow on the ground, away from the sun.
The ground is bright in the light, and dark in the shadow: never dashed.

[![A player casts a shadow on the ground](images/lighting/shadow_on_the_ground.svg)](images/lighting/shadow_on_the_ground.svg)

A block casts a shadow on part of a sprite: that part of the sprite is darker.
A sprite is lit on its sides toward the sun, such as its roof when the sun is high,
and is in its own shadow deeper inside, away from the sun.

[![A block casts a shadow on part of a sprite](images/lighting/sprite_in_shadow.svg)](images/lighting/sprite_in_shadow.svg)

The pillars of a shrine block the light, and the opening between them lets it through.
With the sun above it, the light falls through the opening at the top, between the dashed lines:
the bottom of the opening is lit, and below the lips of the pillars it is in shadow.

[![The lighting of the shrine](images/lighting/shrine_lighting.svg)](images/lighting/shrine_lighting.svg)

The pictures are made by the script [`scripts/create_lighting_images.py`](https://github.com/richelbilderbeek/punl/blob/main/scripts/create_lighting_images.py).

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R27.1 | The sun shines on the 2D world of the game, and things cast shadows | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L751) |
| R27.2 | The angle of the sun follows the time of day of the journey (see R17.7): low in the east in the morning, in level 1, high above Dahl Radam, in level 5, and low in the west in the evening, in level 9. The 'Opening sequence' is in the afternoon | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L793) |
| R27.3 | The sun is always a bit higher than the angle of the slopes of the levels, so that the far side of a slope is not in shadow as a whole | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L819) |
| R27.4 | There is a minimum brightness, as if light is scattered by the sky, so that what is in shadow stays visible | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L781) |
| R27.5 | In [the Ardean View](#6-ardean-view), what is in shadow is shown less bright | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L807) |
| R27.6 | In [the 2D view](#7-the-2d-view), the shadows are shown, when in [developer mode](#20-developer-mode) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L863) |
| R27.7 | Both the blocks and the moving creatures (the player, the enemies and the mobs) cast shadows, in [the Ardean View](#6-ardean-view) and in [the 2D view](#7-the-2d-view) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L910) |
| R27.8 | With the light effects, a frame still takes less than the maximum time of a frame, 16.7 milliseconds (see R23.6.4) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L1220) |
| R27.9 | In [the 2D view](#7-the-2d-view), what is in shadow darkens all sprites, not only the background, as in [the Ardean View](#6-ardean-view) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L939), [2](screenshots/2026-12-26_light/sprites_in_shadow.png) |
| R27.10 | Something is in the light of the sun when nothing is between it and the sun, else it is in shadow. The surface of the ground is lit as a whole: what is on top of a block is in the light or in shadow as the point just above it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L996) |
| R27.11 | The ground is bright in the light and dark in the shadow, never dashed: on flat ground, a shadow is one dark part, and the ground at both sides of it is bright | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L999), [2](screenshots/2026-12-26_light/ground_lit_as_a_whole.png) |
| R27.12 | As in [simple shadow casting in 2D](https://www.playchilla.com/simple-shadow-casting-in-2d), something casts a shadow behind the line between its two extreme points, as seen from the sun: between the sunbeams through these points, away from the sun. A sprite is lit in front of that line, on its top and its side toward the sun, and is in its own shadow behind it, in [the Ardean View](#6-ardean-view) and in [the 2D view](#7-the-2d-view), from [#150](https://github.com/richelbilderbeek/punl/issues/150) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L1020) |
| R27.13 | In [the 2D view](#7-the-2d-view), the edges of the shadows are straight lines, not blocky | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L1196) |
| R27.14 | The pillars of the shrine of Dahl Radam block the sunlight, and the opening between them lets it through: with the sun above it, the bottom of the opening is in the light, while the inside of the pillars, below their lips, is in shadow. This is drawn in the image of [the lighting of the shrine](images/lighting/shrine_lighting.svg) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L1118) |
| R27.15 | A character with the sun high in the east is lit on its top and its east side, and is dark on its west side, from [#150](https://github.com/richelbilderbeek/punl/issues/150) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L1056) |
| R27.16 | In [the 2D view](#7-the-2d-view), the light is white where the sun shines, not yellow or brown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L771) |
| R27.17 | In [the 2D view](#7-the-2d-view), a character, such as the player or an nsana, casts its shadow by its outline, not by the box around it: next to its head, where the box is empty, no shadow is cast, so its shadow on the ground is shorter, from [#150](https://github.com/richelbilderbeek/punl/issues/150) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L1079), [2](screenshots/2026-12-28_lighting_150/journey.png) |
| R27.18 | In [the 2D view](#7-the-2d-view), the sun does not shine below the level, where a deep house can be | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L1250) |
| R27.19 | Whenever a flashbang is used, the shadows are not shown, and the background stays perfectly dark: no sunlight is drawn, from [#160](https://github.com/richelbilderbeek/punl/issues/160) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/light.rs#L827), [2](images/how_to_play_flashbang.png) |

## 28. Colour-blind support

Requirements to let colour-blind players play, as [the Ardean View](#6-ardean-view) relies on telling colours apart.
With red-green colour blindness, the most common kind, green and red look alike,
but blue and orange are easy to tell apart.

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R28.1 | Punl provides colour-blind support: the colours of the game, including those of [the Ardean View](#6-ardean-view), can be remapped from the full spectrum (red-green-blue) to a spectrum that colour-blind players can tell apart (orange-blue) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/colour_blind.rs#L121) |
| R28.2 | In [the 'Options' screen](#options-screen), the player can select regular colours or colour-blind friendly ones | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/colour_blind.rs#L157), [2](screenshots/2026-12-26_menu_items/options.png) |
| R28.3 | Sprites are provided for both visual spectra | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/colour_blind.rs#L292) |
| R28.4 | With the colour-blind colours, dangerous colours (magenta, red and orange) become orange, harmless colours (green and cyan) become cyan, blues stay blue, and greys stay the same | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/colour_blind.rs#L124) |
| R28.5 | With the colour-blind colours, [the Ardean View](#6-ardean-view) shows the colour-blind colours | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/colour_blind.rs#L187) |
| R28.6 | With the colour-blind colours, [the 2D view](#7-the-2d-view) shows the colour-blind sprites of the tiles, the enemies, the mobs and the items | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/colour_blind.rs#L207) |
| R28.7 | With the colour-blind colours, [the 2D view](#7-the-2d-view) also shows the player and the cross in the colour-blind colours | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/colour_blind.rs#L254) |

## 29. File sizes

Requirements to track how much storage the project takes, from [#109](https://github.com/richelbilderbeek/punl/issues/109).

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R29.1 | The website has a ['File sizes' page](file_sizes.md), that shows how much storage the project takes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2662) |
| R29.2 | The 'File sizes' page shows (1) how much storage the current version takes, (2) a per-commit history of how much storage the project takes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2672) |
| R29.3 | For the current version, the 'File sizes' page shows the size of the full repository (including its version history), of the repository without version history (such as a shallow copy) and of the files needed to build the executable | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2682) |
| R29.4 | The 'File sizes' page links to a table that is stored as a CSV called [`docs/file_sizes.csv`](https://github.com/richelbilderbeek/punl/blob/main/docs/file_sizes.csv), that shows the commits that changed the file sizes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2698) |
| R29.4.1 | The column names of the table of file sizes are 'Commit', 'Full repository (MB)', 'Without version history (MB)', 'Files to build (MB)' and 'Commit message' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2701) |
| R29.5 | The 'File sizes' page is updated by the CI script that builds the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2715) |
| R29.6 | The table that contains the commits that changed the file sizes is displayed as a timeplot, where each commit is a timepoint. The commit numbers are not visible | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2728) |
| R29.6.1 | On the y-axis, the timeplot of the file sizes shows the size in megabytes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2730) |
| R29.6.2 | In the timeplot of the file sizes, each of the three sizes is shown by a differently colored line | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2731) |
| R29.6.3 | The script to create the timeplot of the file sizes can be found at [`docs/scripts/create_file_sizes_plot.py`](https://github.com/richelbilderbeek/punl/blob/main/docs/scripts/create_file_sizes_plot.py) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2733) |

## 30. Organisms

Requirements about the organisms of Arde, from [#117](https://github.com/richelbilderbeek/punl/issues/117).

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R30.1 | The organisms of Arde in the game follow the book, as in Table 3. Where the book and the game differ, the book is right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2797) |
| R30.2 | Table 3 shows, for each organism in the game, its name (linking to its sprite), how it looks, the organism on Earth it is most similar to, and its size (width × height) in meters | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2799) |
| R30.3 | Every organism in Table 3 is described on [the 'Arde' page](arde.md) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L2825) |
| R30.4 | The game displays the organisms at the correct size, as in Table 3. An organism that would be 1 pixel or smaller is not displayed in the game, but is mentioned during the journey, see R17.9, from [#143](https://github.com/richelbilderbeek/punl/issues/143) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/organisms.rs#L178) |
| R30.4.1 | The game's block size is based on the height of an nsana: an nsana is 2 blocks high, from [#143](https://github.com/richelbilderbeek/punl/issues/143) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L257) |
| R30.5 | Plants do not have hearts, nor brains. The 2D sprites of plants show neither, from [#168](https://github.com/richelbilderbeek/punl/issues/168) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/organisms.rs#L214) |

Table 3: the organisms of Arde in the game.
The book gives the size of the Bes Sallur only; the other sizes, marked with ~, are estimates.

| Organism | How it looks | Most similar on Earth | Size (width × height, in meters) |
|----------|--------------|-----------------------|----------------------------------|
| [Ardean (the player and the nsana)](sprites/player_1.svg) | Upright, with two arms on each side and two legs | Human | ~0.4 × 1.0 |
| [Jirri Basla](sprites/jirri_basla.svg) | Two long leaves flat on the ground, with a bulb of wrapped leaves in the middle | Onion | ~1.0 × 0.1 |
| [Ilma Kabosh](sprites/ilma_kabosh.svg) | A floating sea plant without a stalk: branched roots below and four pairs of leaves, some of which form air chambers and sails | Water hyacinth | ~0.6 × 0.15 |
| [Balat Srar](sprites/balat_srar.svg) | A shellfish between two curved, hinged shells that spiral at the hinge | Lamp shell (brachiopod) | ~0.03 × 0.1 |
| [Mil Dwili](sprites/mil_dwili.svg) | A giant floating carnivorous plant with air chambers on top and two long dangling arms | Portuguese man o' war | ~1.5 × 3 |
| [Kobor Hoot](sprites/kobor_hoot.svg) | The larger fish: three body segments with jointed inner bones and fins with gills | Cod | ~0.5 × 0.15 |
| [Ara Hoot](sprites/ara_hoot.svg) | The smaller fish: four to eight bony segments; like a cross between a centipede and a fish | Sardine | ~0.2 × 0.05 |
| [Tahti Neml](sprites/tahti_neml.svg) | A small creature that burrows through wet soil | Short-tailed shrew | ~0.1 × 0.04 |
| [Bes Sallur](sprites/bes_sallur.svg) | A long, thin, scaly flying snake that swoops down and traps its prey between its head and tail | Flying snake | 0.9 × 0.1, some are gigantic |
| [Ra Nifid](sprites/ra_nifid.svg) | An intelligent animal on three legs, with claws, that waits in a burrow next to a pond it dams up | Chimpanzee | ~1.0 × 0.8 |
| [Zar Hyet](sprites/zar_hyet.svg) | Very small, thread-like creatures in water | Roundworm | ~0.005 × 0.0005 |
| [Hadmsh Hab](sprites/hadmsh_hab.svg) | Algae-like organisms floating near the surface of the water | Kelp | ~0.05 × 0.01 |
| [Bar Prala](sprites/bar_prala.svg) | A mushroom-shaped plant at the bottom of the water | Mushroom | ~0.03 × 0.04 |

## 31. The Arde page

Requirements about the page about Arde, from [#152](https://github.com/richelbilderbeek/punl/issues/152).

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R31.1 | [The 'Arde' page](arde.md) does not tell in which level things are encountered. This information is in Table 4 instead | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3126) |

Table 4: in which level things of Arde are encountered in the game.

| Level | What is encountered |
|-------|---------------------|
| 1 | The sun at 42° above the horizon; with a key, the houses below the doors |
| 3 | Rain, near the fields of Jirri Basla |
| 4 | Rain and shallow rivers on the slopes of Dahl Radam; the remains of the dam of the Punizlans; the Bes Sallur |
| 5 | The high, flat plateau; the sun straight above; the Bes Sallur |
| 6 | Rain and shallow rivers on the slopes of Dahl Radam; the remains of the counter-dam of the Vanizlans; the Bes Sallur |
| 7 | Rain, near the fields of Jirri Basla |

## 32. Points of interest

Requirements about the points of interest of Arde, from [#153](https://github.com/richelbilderbeek/punl/issues/153).

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R32.1 | [The 'Arde' page](arde.md#points-of-interest) has an overview of all points of interest of Arde, and describes each of them | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3282) |
| R32.2 | The points of interest are listed in Table 5, from west to east, with where they are and a description | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3284) |
| R32.3 | Every point of interest in Table 5 is in the overview on the 'Arde' page | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L3297) |

Table 5: the points of interest of Arde.

| Place | Where | Description |
|-------|-------|-------------|
| Fiddib Har | West and east of Ajem Kollosh | The ocean that covers three quarters of Arde |
| Punizla | West of Ajem Kollosh | The low-lying land of the Punizlans, where the journey starts |
| Is Felblt | Punizla | The capital of Punizla, an underground city |
| Maj Nunblt | Punizla | A city with the Punizlan institute of science |
| Sema Rhublt | Punizla | A city where Yendred stays with distant relations |
| The dam of the Punizlans | Dahl Radam, at the Punizla side | The remains of the dam built to flood Vanizla, see R17.4 |
| Dahl Radam | Center of Ajem Kollosh | The high, sacred plateau, which is level 5 |
| The Shrine of Dahl Radam | Center of Dahl Radam | The shrine over which Punizla and Vanizla are in conflict, see R17.8 |
| The counter-dam of the Vanizlans | Dahl Radam, at the Vanizla side | The remains of the dam built to prevent being flooded, see R17.5 |
| Vanizla | East of Ajem Kollosh | The low-lying land of the Vanizlans, where the journey ends |
| Okbra | Vanizla | The town of Drabk, the sharak |
| The shrine of Amada | Vanizla | A shrine near which, some say, Drabk can be found |

## 33. Houses

A closed door marks a house, under the ground.

[![closed_door_stairs](sprites/tiles/closed_door_stairs.svg){ width="48" }](sprites/tiles/closed_door_stairs.svg) [![closed_door](sprites/tiles/closed_door.svg){ width="48" }](sprites/tiles/closed_door.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R33.1 | A closed door marks a house, under the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1635), [2](screenshots/2026-12-23_release_0_20/closed_doors.png) |
| R33.1.1 | the first and the last level are in cities, and have at least 10 closed doors. The second and the one-but-last level have 5 closed doors | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1695) |
| R33.1.2 | the left half of a closed door, `closed_door_stairs`, is a swing stairs: it looks like a stairs of at least 3 steps, swung flat: as a stairs going up to the door, rotated 45 degrees clockwise, so that the staircase is horizontal | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1585), [2](screenshots/2026-12-23_release_0_20/closed_doors.png) |
| R33.1.2.1 | the right half of a closed door, `closed_door`, is the door, between the swing stairs and the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1588), [2](screenshots/2026-12-23_release_0_20/closed_doors.png) |
| R33.1.3 | A closed door lies in the ground and is two blocks wide: a horizontal stairs (`closed_door_stairs`) and the closed door itself (`closed_door`), both white, with a regular ground block at its left and at its right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1636), [2](screenshots/2026-12-23_release_0_20/closed_doors.png) |
| R33.1.4 | A closed door has no line at its top, so that it does not look as if there is ground on top of it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1639), [2](screenshots/2026-12-23_release_0_20/closed_doors.png) |
| R33.1.5 | The player can walk over a closed door | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1641), [2](screenshots/2026-12-23_release_0_20/closed_doors.png) |
| R33.2 | Levels 1, 4 and 7 each have one key of a house, in a crate in the ground. Other levels have none | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L733) |
| R33.2.1 | In level 1, the crate with the key lies beyond at least three closed doors, so that the player has noticed these entries before finding the first key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L748) |
| R33.3 | A player that opens a key crate gets its key, and keeps it when dying. Each level gives a player only one key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L762) |
| R33.4 | With a key, [the 2D view](#7-the-2d-view) shows the houses below the closed doors. Without a key, it does not | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L788) |
| R33.5 | A house has at least two floors, each 3 blocks high: small and family houses have 2, city houses 3. Houses are 4, 7 or 11 blocks wide, and never overlap | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L816) |
| R33.6 | With 3 keys, a player enters a house by standing on its door and pressing Down. The game then shows [the 2D view](#7-the-2d-view) and waits. After 6 seconds inside, the player walks back up to its door. With fewer keys, the player cannot enter | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L844) |
| R33.7 | The first house that a player enters in a level gives an extra life. Other houses, and a house entered before, tell a story about Arde | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L879) |
| R33.8 | A house never overlaps with anything else below ground, such as quicksand, water, a pit or a plant: around its room is only ground. A house that would, is smaller or deeper, with a longer staircase | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L900) |
| R33.9 | When a player finds a key, the sound of a key turning in a lock is played. A crate that gives no new key makes no such sound | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L970) |
| R33.10 | A city house, 11 blocks wide, is only below ground where there is a city: in the city levels, levels 1, 4, 8 and 9. Elsewhere, houses are small or family houses | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L952) |
| R33.11 | A player that enters a house walks down its stairs to its lowest floor, and is inside the house, which is big enough for it. The extra life or the story only appear once the player is inside | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1012) |
| R33.12 | A house has one straight flight of stairs, from its door down to the left, with 2 blocks of headroom, into the top floor of the house, which lies to the left of its door | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1047) |
| R33.13 | Both halves of a door are open while a player is on its way into its house, in it, or on its way out | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1083) |
| R33.14 | The floors of a house are joined by swing stairs, that a player walks down, floor by floor | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1135) |
| R33.15 | The stairs inside a house swing: the part of a flight of stairs that can bend down is only down while a player walks on that flight, else it is swung up against the ceiling, so that a player can walk below it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1162) |
| R33.16 | In a house, furniture is folded into the floor and other things hang on the side walls, so that nothing on a floor blocks the way | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1223) |
| R33.17 | Each floor of a house is reachable by a stairs | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1294) |
| R33.18 | Each floor of a house has two sections: an arrival section from the top, and an arrival section from the bottom | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1320) |
| R33.18.1 | The section of a floor to arrive at from the top is reached by a stairs that can bend down | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1340) |
| R33.18.2 | The section of a floor to arrive at from the bottom is reached by a solid, unbendable stairs | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1359) |
| R33.18.3 | The section of a floor to arrive at from the top is its left part. The section to arrive at from the bottom is its right part, at the right wall, 1 block higher than the left part, as in the figure on page 10 of the book | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1375) |
| R33.19 | The two sections of a floor are connected by a foldable stairs, at the side of the section to arrive at from the top | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1401) |
| R33.19.1 | The foldable stairs between the two sections of a floor is 1 block of stairs, up to the right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1426) |
| R33.20 | A flight of stairs between two floors goes from the right part of a floor down to the left, 4 blocks, to the left part of the floor below. Its top block is solid, its lower 3 blocks can bend down | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1441) |
| R33.21 | The way down in a house zigzags: down a flight of stairs to the left, onto the left part of a floor, over the foldable stairs to its right part, then down the next flight to the left | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L1458) |

## 34. Rivers

Temporary rivers flow on the slopes of Dahl Radam.

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R34.1 | Temporary rivers flow in levels 4 and 6, on the slopes of Dahl Radam: the first after a short while, then again and again | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/river.rs#L321) |
| R34.2 | A river flows downhill: west in level 4, east in level 6 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/river.rs#L341) |
| R34.3 | A river is shallow: it flows over the ground, less than half as deep as a player is high, so that a player can stand in it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/river.rs#L354) |
| R34.4 | A river pushes a player that stands in it a little bit downstream. A jumping player is not pushed | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/river.rs#L369) |
| R34.5 | A river never pushes a player into quicksand | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/river.rs#L408) |
| R34.6 | [The 2D view](#7-the-2d-view) and [the Ardean View](#6-ardean-view) show the water of a river | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/river.rs#L421) |
| R34.7 | When a river comes, the character says so, and the rush of water is heard | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/river.rs#L440) |
