# Requirements

These are the requirements of Super Nsana Brothers.
A checked box means the requirement is done.
This file is used to communicate about the game:
add, change or remove requirements here.

## General

- [ ] A game like Super Mario Bros, with some twists (the twists are yet to be decided)
- [x] Written in Rust, using the Bevy game engine
- [x] The code is at <https://github.com/richelbilderbeek/super_nsana_brothers>
- [x] Developed using test-driven development: write a minimal test first,
  commit, confirm that the code is broken, fix the code,
  confirm that the code works again, then commit and push
- [x] All requirements are kept in `docs/requirements.md`,
  with a checkbox in front of each requirement

## Level

- [x] One level, similar to Super Mario Bros level 1-1
- [x] The level is stored in a Tiled map, read with the
  [`tiled` crate](https://docs.rs/tiled/latest/tiled/),
  so it can be edited with the [Tiled map editor](https://www.mapeditor.org/)

## Images and text

- [ ] ~~Placeholder images in the PNG format,
  of the same size as the original sprites~~:
  replaced by the SVG requirement below
- [ ] The images are SVG files, with placeholder outlines of the characters,
  for all sprites
- [ ] All text in the game is only outlines of the letters

## Menu

- [ ] A menu screen with 'Start', 'Create', 'About' and 'Quit'
- [ ] 'Start' plays the first (and only) level
- [ ] 'Create' starts a level editor.
  On hold: ignore the level editor for now
- [ ] 'About' shows information about the game
- [ ] 'Quit' quits the game

## Continuous integration

- [ ] A CI script that checks if the build works
- [ ] A CI script that checks for 100% code coverage
- [ ] A CI script that spellchecks all Markdown files
- [ ] A CI script that checks for broken links

## Website

- [ ] A Zensical website that tells about the game
- [ ] The website shows these requirements
- [ ] The website uses fonts that are only outlines of the letters
