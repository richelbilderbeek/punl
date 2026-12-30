#!/bin/bash
#
# Build and run the game.
#
# Usage, from any folder:
#
#   ./docs/scripts/build_and_run.sh
#
# To start the game in developer mode:
#
#   ./docs/scripts/build_and_run.sh --iloverichel
#
# This needs Rust, see https://www.rust-lang.org/tools/install.
# On Linux, Bevy also needs some system libraries,
# see https://bevy.org/learn/quick-start/getting-started/setup/
#
# The first build takes some minutes, later builds are faster.
set -e

# Go to the root of the repository, where Cargo.toml is
cd "$(dirname "$0")/../.."

# Build the game in release mode, as it runs much faster then, and run it,
# with the arguments of this script, such as --iloverichel
cargo run --release -- "$@"
