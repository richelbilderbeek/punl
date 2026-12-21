# Super Ardean Brothers

![Super Ardean Brothers](images/logo.png){ width="200" }

Super Ardean Brothers is a platformer inspired by a famous platform game,
made with [Rust](https://www.rust-lang.org/)
and the [Bevy](https://bevy.org/) game engine.

Its twist is the Ardean View: a circle around the character
that shows the color of the first block the character sees in each direction,
see [how to play](how_to_play.md).

It has a menu and 32 levels, one for each level of a famous platform game.
Level 1 is similar to level 1-1 of that game.
After clearing a level, the next level starts. After the last level, you win the game.
Levels are edited with Tiled, see [editing levels](editing_levels.md).
The images are placeholders: SVG outlines of the characters and blocks,
of the same size as the sprites of a famous platform game (16 by 16 pixels).
All text in the game is only outlines of the letters.

## Story

The player travels over the land of Arde, westwards,
from Kollosh to Vanizla, on the continent of Ajam Kollosh.

## Inspiration

The game is inspired by the book 'The Planiverse'
by [A. K. Dewdney](https://en.wikipedia.org/wiki/A._K._Dewdney),
about a two-dimensional world called Arde, and its people.

## Main menu

The main menu has four items:

| Menu item | What it does                                  |
|-----------|-----------------------------------------------|
| Start 1 player game | Play the level, see [how to play](how_to_play.md). Press the right arrow or '2' to change it to 'Start 2 player game', and the left arrow or '1' to change it back. A 2 player game is not there yet |
| Controls  | Set the keys for left, right, up, down, jump and run |
| About     | Show information about the game               |
| Quit      | Quit the game                                 |

Use the arrow keys and Enter, or the mouse, to pick a menu item.
Or press the first letter of a menu item: ++s++ for Start, ++a++ for About
and ++q++ for Quit.

## Get the game

The source code is on
[GitHub](https://github.com/richelbilderbeek/super_ardean_brothers).
See [development](development.md) for how to build and run it.

## License

Super Ardean Brothers is free software, licensed under the
[GPL-3.0](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/LICENSE).
