# Requirements

These are the requirements of Super Nsana Brothers.
A checked box means the requirement is done.
This file is used to communicate about the game:
add, change or remove requirements here.

## General

- [ ] A game like a famous platform game, with some twists (the twists are yet to be decided)
- [x] The game and website do not refer to the famous platform game by name:
  use 'a famous platform game' instead
- [x] The walking enemy is called 'walk_enemy'
- [x] Written in Rust, using the Bevy game engine
- [x] The code is at <https://github.com/richelbilderbeek/super_nsana_brothers>
- [x] Developed using test-driven development: write a minimal test first,
  commit, confirm that the code is broken, fix the code,
  confirm that the code works again, then commit and push
- [x] All requirements are kept in `docs/requirements.md`,
  with a checkbox in front of each requirement
- [ ] Postponed until Richel says so:
  a script that converts the game so that it can be played online
  on the website (Bevy can be compiled to WebAssembly)

## Levels

- [x] The game has 10 levels
- [x] Level 1 is similar to level 1-1 of a famous platform game
- [x] Levels 2 to 10 are empty and cannot yet be reached
- [x] The levels are stored in Tiled maps, read with the
  [`tiled` crate](https://docs.rs/tiled/latest/tiled/)
- [x] Levels are edited with the [Tiled map editor](https://www.mapeditor.org/);
  the game has no level editor
- [ ] ~~'Create' starts a level editor~~:
  removed, levels are edited with Tiled instead

## Images and text

- [ ] ~~Placeholder images in the PNG format,
  of the same size as the sprites of a famous platform game~~:
  replaced by the SVG requirement below
- [x] The images are SVG files, with placeholder outlines of the characters,
  for all sprites
- [x] All text in the game is only outlines of the letters
- [x] The sprites are simplified to be mostly an outline, with a thicker outline
- [x] Different tiles have different colors, to distinguish them
- [x] A font that only shows the outer outline of letters:
  for a letter such as 'A', the triangle inside the 'A' is absent.
  If created, it is called the Nsana font
- [x] Each letter of this font is drawn as one line that is its outline
  (characters with separate parts, such as 'i', have one outline per part)
- [x] This font is used in the game
- [x] This font is used on the website

## Menu

- [x] A menu screen with 'Start', 'About' and 'Quit'
- [x] 'Start' plays the first level
- [x] 'About' shows information about the game
- [x] 'Quit' quits the game

## Continuous integration

- [x] A CI script that checks if the build works
- [x] A CI script that checks for 100% code coverage
- [x] A CI script that spellchecks all Markdown files
- [x] A CI script that checks for broken links

## Website

- [x] A Zensical website that tells about the game
- [x] The website shows these requirements
- [x] The website uses fonts that are only outlines of the letters
- [x] The font of the website is twice as big, to make it readable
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
