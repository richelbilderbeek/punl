#!/bin/bash
# Take screenshots of the game for the website, in docs/screenshots.
#
# Usage, from the root of the repository:
#
#   ./scripts/take_screenshots.sh
#
# Without a display, this uses a virtual display and software rendering.
# On Ubuntu, these need: sudo apt install xvfb mesa-vulkan-drivers
set -e
mkdir -p docs/screenshots
for screen in menu about playing walking; do
  if [ -n "$DISPLAY" ]; then
    cargo run --example screenshot -- "$screen" "docs/screenshots/$screen.png"
  else
    VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json WGPU_BACKEND=vulkan \
      xvfb-run -a -s "-screen 0 1024x768x24" \
      cargo run --example screenshot -- "$screen" "docs/screenshots/$screen.png"
  fi
done
