# Super Nsana Brothers

[![Build](https://github.com/richelbilderbeek/super_nsana_brothers/actions/workflows/build.yml/badge.svg)](https://github.com/richelbilderbeek/super_nsana_brothers/actions/workflows/build.yml)
[![Check code coverage](https://github.com/richelbilderbeek/super_nsana_brothers/actions/workflows/check_code_coverage.yml/badge.svg)](https://github.com/richelbilderbeek/super_nsana_brothers/actions/workflows/check_code_coverage.yml)
[![Check spelling](https://github.com/richelbilderbeek/super_nsana_brothers/actions/workflows/check_spelling.yml/badge.svg)](https://github.com/richelbilderbeek/super_nsana_brothers/actions/workflows/check_spelling.yml)
[![Check links](https://github.com/richelbilderbeek/super_nsana_brothers/actions/workflows/check_links.yml/badge.svg)](https://github.com/richelbilderbeek/super_nsana_brothers/actions/workflows/check_links.yml)

A platformer inspired by Super Mario Bros,
made with [Rust](https://www.rust-lang.org/)
and the [Bevy](https://bevy.org/) game engine.

Read more on [the website](https://richelbilderbeek.github.io/super_nsana_brothers/).

## Quick start

On Linux, first install the libraries Bevy needs:

```bash
sudo apt install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
```

Then, from the root of this repository:

```bash
cargo run --release
```

## Files

- `src`: the Rust code
- `assets/levels/level_1_1.tmx`: level 1-1, a [Tiled](https://www.mapeditor.org/) map
- `assets/levels/tileset.svg` and `assets/sprites`: placeholder images (SVG outlines)
- `docs`: the website
- `docs/requirements.md`: the requirements, with a checkbox for each
- `scripts/create_placeholder_images.py`: creates the placeholder images

## License

[GPL-3.0](LICENSE)
