#!/bin/bash
# Take screenshots of the game for the website, in docs/screenshots/[folder_name].
#
# Usage, from the root of the repository:
#
#   ./scripts/take_screenshots.sh 2026-12-20_my_change
#
# Without a display, this uses a virtual display and software rendering.
# On Ubuntu, these need: sudo apt install xvfb mesa-vulkan-drivers
set -e
folder="docs/screenshots/${1:?Usage: take_screenshots.sh folder_name}"
mkdir -p "$folder"
for screen in ${SCREENS:-menu menu_2_players about playing walking dying items}; do
  if [ -n "$DISPLAY" ]; then
    cargo run --example screenshot -- "$screen" "$folder/$screen.png"
  else
    VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json WGPU_BACKEND=vulkan \
      xvfb-run -a -s "-screen 0 1024x768x24" \
      cargo run --example screenshot -- "$screen" "$folder/$screen.png"
  fi
done
