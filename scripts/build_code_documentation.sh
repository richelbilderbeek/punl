#!/bin/bash
# Build the documentation of the code, with rustdoc, and put it on the website, in docs/code.
# It shows all types, functions and methods, also those that are private.
# The CI script that builds the website runs this, after every change.
#
# Usage, from the root of the repository:
#
#   ./scripts/build_code_documentation.sh
set -e
cargo doc --no-deps --document-private-items
rm -rf docs/code
cp -r target/doc docs/code
