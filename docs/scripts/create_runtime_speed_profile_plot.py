"""Create the timeplot of the commits that changed the runtime speed,
docs/profile/runtime_speed_profile.svg, from docs/runtime_speed_profiles.csv,
for the 'Run-time speed profile' page.

Usage, from the root of the repository, after scripts/update_profile_history.py:

    python3 docs/scripts/create_runtime_speed_profile_plot.py

Each commit is a timepoint, of which the commit is not shown.
The y-axis shows the time in milliseconds.
The average, median and slowest frame times are each a line in their own color.
The y-axis goes up to the maximum time of a frame, 16.7 ms, shown by a dashed line.
This needs only Python: the plot is written as SVG.
Use `--self-test` to test this script without touching any files.
"""

import csv
import sys

TABLE = "docs/runtime_speed_profiles.csv"
PLOT = "docs/profile/runtime_speed_profile.svg"
# Each measure, in its own color
LINES = [
    ("Average frame (ms)", "Average", "#4080ff"),
    ("Median frame (ms)", "Median", "#40c040"),
    ("Slowest frame (ms)", "Slowest", "#ff4040"),
]
# The maximum time the calculation of a frame can take, for 60 frames per second
MAXIMUM_FRAME_MS = 1000.0 / 60.0
WIDTH, HEIGHT = 640, 360
LEFT, RIGHT, TOP, BOTTOM = 70, 120, 20, 50


def plot(rows):
    """The SVG document of the timeplot of the rows of the table, oldest first"""
    values = [float(row[column]) for row in rows for column, _, _ in LINES]
    # The y-axis goes up to the maximum time of a frame, or higher if a frame took longer
    highest = max(values + [MAXIMUM_FRAME_MS])
    count = max(len(rows), 1)

    def x(index):
        return LEFT + (WIDTH - LEFT - RIGHT) * (index / (count - 1) if count > 1 else 0.5)

    def y(value):
        return TOP + (HEIGHT - TOP - BOTTOM) * (1 - value / highest)

    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" '
        f'viewBox="0 0 {WIDTH} {HEIGHT}" font-family="sans-serif" font-size="12">',
        f'<rect width="{WIDTH}" height="{HEIGHT}" fill="white"/>',
        f'<line x1="{LEFT}" y1="{TOP}" x2="{LEFT}" y2="{HEIGHT - BOTTOM}" stroke="black"/>',
        f'<line x1="{LEFT}" y1="{HEIGHT - BOTTOM}" x2="{WIDTH - RIGHT}" y2="{HEIGHT - BOTTOM}" stroke="black"/>',
    ]
    # The y-axis, in milliseconds
    for step in range(5):
        value = highest * step / 4
        parts.append(f'<text x="{LEFT - 8}" y="{y(value) + 4:.1f}" text-anchor="end">{value:.1f}</text>')
        parts.append(
            f'<line x1="{LEFT - 4}" y1="{y(value):.1f}" x2="{LEFT}" y2="{y(value):.1f}" stroke="black"/>'
        )
    parts.append(
        f'<text x="16" y="{(TOP + HEIGHT - BOTTOM) / 2}" text-anchor="middle" '
        f'transform="rotate(-90 16 {(TOP + HEIGHT - BOTTOM) / 2})">Time per frame (ms)</text>'
    )
    parts.append(
        f'<text x="{(LEFT + WIDTH - RIGHT) / 2}" y="{HEIGHT - 15}" text-anchor="middle">'
        "Commits that changed the runtime speed, oldest at the left</text>"
    )
    # The maximum time of a frame, as a horizontal dashed line
    parts.append(
        f'<line class="maximum" x1="{LEFT}" y1="{y(MAXIMUM_FRAME_MS):.1f}" x2="{WIDTH - RIGHT}" '
        f'y2="{y(MAXIMUM_FRAME_MS):.1f}" stroke="black" stroke-dasharray="6 4"/>'
    )
    legend_y = TOP + 10 + 20 * len(LINES)
    parts.append(
        f'<line x1="{WIDTH - RIGHT + 15}" y1="{legend_y}" x2="{WIDTH - RIGHT + 35}" y2="{legend_y}" '
        f'stroke="black" stroke-dasharray="6 4"/>'
    )
    parts.append(f'<text x="{WIDTH - RIGHT + 40}" y="{legend_y + 4}">Maximum</text>')
    # A line for each measure, with a dot at each commit
    for index, (column, name, color) in enumerate(LINES):
        points = " ".join(f"{x(i):.1f},{y(float(row[column])):.1f}" for i, row in enumerate(rows))
        parts.append(f'<polyline fill="none" stroke="{color}" stroke-width="2" points="{points}"/>')
        for i, row in enumerate(rows):
            parts.append(f'<circle cx="{x(i):.1f}" cy="{y(float(row[column])):.1f}" r="3" fill="{color}"/>')
        legend_y = TOP + 10 + 20 * index
        parts.append(
            f'<line x1="{WIDTH - RIGHT + 15}" y1="{legend_y}" x2="{WIDTH - RIGHT + 35}" y2="{legend_y}" '
            f'stroke="{color}" stroke-width="2"/>'
        )
        parts.append(f'<text x="{WIDTH - RIGHT + 40}" y="{legend_y + 4}">{name}</text>')
    parts.append("</svg>")
    return "\n".join(parts)


def main():
    with open(TABLE) as file:
        rows = list(csv.DictReader(file))
    with open(PLOT, "w") as file:
        file.write(plot(rows))


def self_test():
    rows = [
        {"Commit": "a" * 40, "Average frame (ms)": "1.0", "Median frame (ms)": "0.9",
         "Slowest frame (ms)": "4.0", "Commit message": "Old"},
        {"Commit": "c" * 40, "Average frame (ms)": "2.0", "Median frame (ms)": "1.5",
         "Slowest frame (ms)": "6.0", "Commit message": "Slower"},
    ]
    svg = plot(rows)
    assert svg.count("<polyline") == 3, svg
    colors = {color for _, _, color in LINES}
    assert len(colors) == 3
    assert all(f'stroke="{color}"' in svg for color in colors)
    # The commits are not visible
    assert "aaaaaaa" not in svg and "ccccccc" not in svg and "Slower" not in svg
    assert "(ms)" in svg
    assert plot([]).count("<polyline") == 3
    # The y-axis goes up to the maximum time of a frame, shown by a dashed line
    assert 'class="maximum"' in svg and "stroke-dasharray" in svg
    assert f"{MAXIMUM_FRAME_MS:.1f}</text>" in svg
    print("Self-test passed")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
    else:
        main()
