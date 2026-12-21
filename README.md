# Super Ardean Brothers

[![Build](https://github.com/richelbilderbeek/super_ardean_brothers/actions/workflows/build.yml/badge.svg)](https://github.com/richelbilderbeek/super_ardean_brothers/actions/workflows/build.yml)
[![Check code coverage](https://github.com/richelbilderbeek/super_ardean_brothers/actions/workflows/check_code_coverage.yml/badge.svg)](https://github.com/richelbilderbeek/super_ardean_brothers/actions/workflows/check_code_coverage.yml)
[![codecov](https://codecov.io/gh/richelbilderbeek/super_ardean_brothers/branch/main/graph/badge.svg)](https://codecov.io/gh/richelbilderbeek/super_ardean_brothers)
[![Check spelling](https://github.com/richelbilderbeek/super_ardean_brothers/actions/workflows/check_spelling.yml/badge.svg)](https://github.com/richelbilderbeek/super_ardean_brothers/actions/workflows/check_spelling.yml)
[![Check links](https://github.com/richelbilderbeek/super_ardean_brothers/actions/workflows/check_links.yml/badge.svg)](https://github.com/richelbilderbeek/super_ardean_brothers/actions/workflows/check_links.yml)

A platformer inspired by Super Mario Bros. by Nintendo,
and by the book 'The Planiverse' by A. K. Dewdney,
made with [Rust](https://www.rust-lang.org/)
and the [Bevy](https://bevy.org/) game engine.
Super Mario Bros. is a trademark of Nintendo.
This game is not made by, or affiliated with, Nintendo.

Read more on [the website](https://richelbilderbeek.github.io/super_ardean_brothers/).

## Quick start

On Linux, first install the libraries Bevy needs:

```bash
sudo apt install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
```

Then, from the root of this repository:

```bash
cargo run --release
```

## Releases

Each [release](https://github.com/richelbilderbeek/super_ardean_brothers/releases)
has the game for Linux, Windows and macOS.
Unpack it, then run the game from the unpacked folder,
so that it can find its `assets` folder.

## Files

- `src`: the Rust code
- `assets/levels`: the 32 levels, as [Tiled](https://www.mapeditor.org/) maps
- `assets/levels/tileset.svg` and `assets/sprites`: placeholder images (SVG outlines)
- `docs`: the website
- `docs/requirements.md`: the requirements, with a checkbox for each
- `scripts/create_placeholder_images.py`: creates the placeholder images

## License

[GPL-3.0](LICENSE)
